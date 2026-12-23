use std::{sync::Arc, time::Duration};

use meilisearch_sdk::{client::Client, indexes::Index};

use crate::{Contract, SearchableContract, SearchableEntity};

pub type Task = meilisearch_sdk::task_info::TaskInfo;
type MeilisearchError = meilisearch_sdk::errors::Error;
type MeiliResult<T> = Result<T, MeilisearchError>;

#[derive(clap::Parser)]
pub struct MeilisearchConfig {
    #[clap(long, env, default_value = "http://localhost:7700")]
    pub meilisearch_url: String,
    #[clap(long, env = "MEILI_MASTER_KEY", default_value = "masterKey")]
    pub meilisearch_api_key: Option<String>,
}

impl MeilisearchConfig {
    pub fn create_client(&self) -> MeiliResult<Client> {
        meilisearch_sdk::client::Client::new(
            self.meilisearch_url.clone(),
            self.meilisearch_api_key.clone(),
        )
    }
}

#[derive(Debug, Clone)]
pub struct SearchDatabase {
    client: Arc<Client>,
}

impl SearchDatabase {
    pub fn new_from_config(config: MeilisearchConfig) -> MeiliResult<Self> {
        Ok(Self::new(config.create_client()?))
    }

    pub fn new(client: Client) -> Self {
        Self {
            client: Arc::new(client),
        }
    }

    pub fn contracts_index(&self) -> Index {
        self.client.index("contracts")
    }

    pub fn entities_index(&self) -> Index {
        self.client.index("entities")
    }

    pub async fn save_contracts(&self, contracts: Vec<Contract>) -> MeiliResult<Task> {
        let contracts: Vec<SearchableContract> = contracts.into_iter().map(Into::into).collect();
        let index = self.contracts_index();
        index.add_documents(&contracts, Some("id")).await
    }

    pub async fn delete_contracts(&self, ids: &[i64]) -> MeiliResult<Task> {
        self.contracts_index().delete_documents(ids).await
    }

    pub async fn save_entities(&self, entities: &[SearchableEntity]) -> MeiliResult<Task> {
        let index = self.entities_index();
        index.add_documents(entities, Some("id")).await
    }

    pub async fn delete_entities(&self, ids: &[&str]) -> MeiliResult<Task> {
        self.entities_index().delete_documents(ids).await
    }

    pub async fn clear_indexes(&self, timeout: Duration) -> MeiliResult<()> {
        let contract_task = self.contracts_index().delete_all_documents().await?;
        let entity_task = self.entities_index().delete_all_documents().await?;

        self.wait_for_success(contract_task, timeout).await?;
        self.wait_for_success(entity_task, timeout).await?;

        Ok(())
    }

    /// Waits for the task to finish, and returns its error if it failed.
    pub async fn wait_for_success(&self, task: Task, timeout: Duration) -> MeiliResult<()> {
        let client = &self.client;
        let timeout = Some(timeout);
        let task = task.wait_for_completion(client, None, timeout).await?;

        if task.is_failure() {
            return Err(task.unwrap_failure().into());
        }

        Ok(())
    }
}
