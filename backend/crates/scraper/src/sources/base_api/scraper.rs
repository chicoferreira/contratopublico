use std::{str::FromStr, time::Duration};

use anyhow::Context;
use croner::Cron;
use jiff::{Timestamp, ZonedDateTime, tz::TimeZone};
use log::{error, info, warn};

use common::ContractSource;

use crate::sources::{base_api::client::BaseApiClient, db::RawContractDatabase};

// Every hour, on the hour (UTC)
const RECENT_SYNC_SCHEDULE: &str = "0 0 * * * *";
// Every Sunday at 04:00 (UTC)
const FULL_SYNC_SCHEDULE: &str = "0 0 4 * * Sun";
const RECENT_SYNC_LOOKBACK_DAYS: u16 = 2;
const BATCH_SIZE: usize = 1000;
const MAX_FULL_SYNC_DELETIONS: i64 = 10_000;

pub async fn run_sync_task(client: BaseApiClient, raw_contract_database: RawContractDatabase) {
    let recent_schedule = Cron::from_str(RECENT_SYNC_SCHEDULE).unwrap();
    let full_schedule = Cron::from_str(FULL_SYNC_SCHEDULE).unwrap();

    loop {
        let now = ZonedDateTime::now().with_time_zone(TimeZone::UTC);
        let next_recent = recent_schedule.find_next_occurrence(&now, false).unwrap();
        let next_full = full_schedule.find_next_occurrence(&now, false).unwrap();
        let next = (&next_recent).min(&next_full);

        info!("Next recent BASE API sync at {next_recent}, next full sync at {next_full}");

        let wait = Timestamp::now().duration_until(next.timestamp());
        tokio::time::sleep(wait.try_into().unwrap_or_default()).await;

        if next_full <= next_recent {
            if let Err(e) = sync_all(&client, &raw_contract_database).await {
                error!("Failed to download every BASE API contract:\n{e:?}");
            }
        } else if let Err(e) = sync_recent(&client, &raw_contract_database).await {
            error!("Failed to download recent BASE API contracts:\n{e:?}");
        }
    }
}

pub async fn sync_all(
    client: &BaseApiClient,
    raw_contract_database: &RawContractDatabase,
) -> anyhow::Result<()> {
    // The first year that the BASE API has contracts is 2012, so we start from there
    const FIRST_YEAR: u16 = 2012;

    let mut snapshot = raw_contract_database
        .begin_snapshot(ContractSource::BaseApi)
        .await
        .context("Failed to start the BASE API snapshot")?;

    for year in FIRST_YEAR..=ZonedDateTime::now().with_time_zone(TimeZone::UTC).year() as u16 {
        let mut delays = [2, 4, 8, 16].map(Duration::from_mins).into_iter();
        let contracts = loop {
            let response = client
                .fetch_by_year(year)
                .await
                .with_context(|| format!("Failed to fetch contracts of {year}"))?;
            if let Some(contracts) = response {
                break contracts;
            }

            let Some(delay) = delays.next() else {
                anyhow::bail!("BASE API returned no contracts for {year} on every attempt");
            };
            warn!("BASE API returned no contracts for {year}, retrying in {delay:?}");
            tokio::time::sleep(delay).await;
        };

        info!("Fetched {} BASE API contracts of {year}", contracts.len());

        for batch in contracts.chunks(BATCH_SIZE) {
            snapshot
                .add(batch.iter().map(|contract| (contract.id, contract)))
                .await
                .context("Failed to add contracts to the BASE API snapshot")?;
        }
    }

    let deleted = snapshot
        .merge()
        .await
        .context("Failed to merge the BASE API snapshot")?;

    anyhow::ensure!(
        deleted <= MAX_FULL_SYNC_DELETIONS,
        "The BASE API snapshot would delete {deleted} contracts, more than the limit of {MAX_FULL_SYNC_DELETIONS}, so nothing was saved"
    );

    snapshot
        .commit()
        .await
        .context("Failed to save the BASE API snapshot")?;

    info!("Deleted {deleted} contracts that are no longer in the BASE API");

    Ok(())
}

async fn sync_recent(
    client: &BaseApiClient,
    raw_contract_database: &RawContractDatabase,
) -> anyhow::Result<()> {
    let contracts = client
        .fetch_by_previous_days(RECENT_SYNC_LOOKBACK_DAYS)
        .await
        .context("Failed to fetch recent contracts")?
        .context("BASE API returned no recent contracts")?;

    info!("Fetched {} recent BASE API contracts", contracts.len());

    for batch in contracts.chunks(BATCH_SIZE) {
        let contracts = batch.iter().map(|contract| (contract.id, contract));
        raw_contract_database
            .save_contracts(ContractSource::BaseApi, contracts)
            .await
            .context("Failed to save raw contracts in database")?;
    }

    Ok(())
}
