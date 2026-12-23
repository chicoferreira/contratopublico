mod joiner;

use std::{collections::HashSet, time::Duration};

use anyhow::Context;
use common::{
    db::ContractDatabase,
    searchdb::{SearchDatabase, Task},
};
use log::{error, info};

use crate::{
    join::joiner::{Sources, join_contract},
    sources::db::{QueuedContract, RawContractDatabase},
};

const RETRY_INTERVAL: Duration = Duration::from_mins(1);
const BATCH_SIZE: i64 = 5000;
const SEARCH_UPDATE_TIMEOUT: Duration = Duration::from_hours(1);

pub async fn run_join_task(
    raw_contract_db: RawContractDatabase,
    contract_db: ContractDatabase,
    search_db: SearchDatabase,
    join_interval: Duration,
) {
    let mut listener = match raw_contract_db.get_join_queue_listener().await {
        Ok(listener) => listener,
        Err(e) => {
            error!("Failed to listen to the join queue:\n{e:?}");
            return;
        }
    };

    loop {
        match join_pending(&raw_contract_db, &contract_db, &search_db).await {
            Ok(search_updates) => {
                // In the background, as Meilisearch can take long to apply them
                tokio::spawn(log_failed_updates(search_db.clone(), search_updates));
            }
            Err(e) => {
                error!("Failed to join contracts:\n{e:?}");
                tokio::time::sleep(RETRY_INTERVAL).await;
                continue;
            }
        }

        if let Err(e) = listener.try_recv().await {
            error!("Failed to wait for the join queue:\n{e:?}");
            tokio::time::sleep(RETRY_INTERVAL).await;
            continue;
        }

        // Wait before the next join so new contracts pile up in the queue and reach Meilisearch
        // as one update. The portal scraper queues contracts one by one, and each Meilisearch
        // update reindexes the whole index, so this avoids wasting a lot of CPU on reindexing.
        tokio::time::sleep(join_interval).await;
    }
}

async fn log_failed_updates(search_db: SearchDatabase, updates: Vec<Task>) {
    for update in updates {
        let id = update.task_uid;
        let wait = search_db.wait_for_success(update, SEARCH_UPDATE_TIMEOUT);
        if let Err(e) = wait.await {
            error!("Meilisearch task {id} did not succeed: {e}");
        }
    }
}

async fn join_pending(
    raw_contract_db: &RawContractDatabase,
    contract_db: &ContractDatabase,
    search_db: &SearchDatabase,
) -> anyhow::Result<Vec<Task>> {
    let mut search_updates = vec![];
    let mut last_id = i64::MAX;
    let mut joined = 0;
    let mut deleted = 0;
    let mut failed = 0;

    loop {
        // Drain the entity queue first so indexing resumes after a restart even if no new contracts arrive.
        let entity_updates = index_pending_entities(contract_db, search_db)
            .await
            .context("Failed to index queued entities")?;
        search_updates.extend(entity_updates);

        // Newest first, so recent contracts don't wait behind a large backlog
        let queued = raw_contract_db
            .list_queued_before(last_id, BATCH_SIZE)
            .await
            .context("Failed to fetch queued contracts")?;

        let Some(last) = queued.last() else {
            break;
        };
        last_id = last.entry.contract_id;

        let mut contracts = vec![];
        let mut entities = vec![];
        let mut deleted_ids = vec![];
        let mut joined_entries = vec![];

        for QueuedContract { entry, api, portal } in queued {
            let id = entry.contract_id;

            match Sources::new(&api, &portal) {
                None => deleted_ids.push(id),
                Some(sources) => match join_contract(sources) {
                    Ok(joined) => {
                        contracts.push(joined.contract);
                        entities.extend(joined.entities);
                    }
                    Err(e) => {
                        error!("Failed to join contract {id}:\n{e:?}");
                        failed += 1;
                        continue;
                    }
                },
            }

            joined_entries.push(entry);
        }

        if !contracts.is_empty() {
            contract_db
                .insert_batch(&contracts, &entities)
                .await
                .context("Failed to save contracts")?;

            joined += contracts.len();

            let update = search_db
                .save_contracts(contracts)
                .await
                .context("Failed to save contracts to search")?;
            search_updates.push(update);
        }

        deleted += deleted_ids.len();

        if !deleted_ids.is_empty() {
            contract_db
                .delete_contracts(&deleted_ids)
                .await
                .context("Failed to delete contracts")?;

            let update = search_db
                .delete_contracts(&deleted_ids)
                .await
                .context("Failed to delete contracts from search")?;
            search_updates.push(update);
        }

        raw_contract_db
            .dequeue(&joined_entries)
            .await
            .context("Failed to remove joined contracts from the queue")?;
    }

    if joined > 0 || deleted > 0 || failed > 0 {
        info!("Joined {joined} contracts, deleted {deleted}, {failed} failed");
    }

    Ok(search_updates)
}

async fn index_pending_entities(
    contract_db: &ContractDatabase,
    search_db: &SearchDatabase,
) -> anyhow::Result<Vec<Task>> {
    let mut search_updates = vec![];

    loop {
        let ids = contract_db.list_queued_entities(BATCH_SIZE).await?;
        if ids.is_empty() {
            return Ok(search_updates);
        }

        let entities = contract_db.get_searchable_entities(&ids).await?;
        if !entities.is_empty() {
            search_updates.push(search_db.save_entities(&entities).await?);
        }

        // If some ids were not found in the database is because every contract they appeared in was deleted in a new rejoin.
        // In that case, they need to be removed from the search index too.
        if entities.len() < ids.len() {
            // The deleted entities are the difference between `ids` and `entities`
            let present: HashSet<_> = entities.iter().map(|entity| entity.id.as_str()).collect();
            let deleted: Vec<_> = ids
                .iter()
                .map(String::as_str)
                .filter(|id| !present.contains(id))
                .collect();

            search_updates.push(search_db.delete_entities(&deleted).await?);
        }

        // Only the joiner changes contract_entities, so no race condition exists.
        contract_db.dequeue_entities(&ids).await?;
    }
}
