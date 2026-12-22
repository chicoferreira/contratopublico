use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

use anyhow::Context;
use common::{
    Contract, SearchableContract, SearchableEntity,
    db::{
        ContractDatabase,
        entity::{Entity, EntityName},
        statistics::Statistics,
    },
    searchdb::SearchDatabase,
};
use meilisearch_sdk::{
    search::{SearchResult, SearchResults},
    settings::{PaginationSetting, Settings},
};
use serde::Serialize;

use crate::{
    error::AppResult,
    filter::Filters,
    sort::{ContractSortField, EntitySortField, SortBy},
};

const RANKING_RULES: [&str; 6] = [
    "words",
    "typo",
    "proximity",
    "sort",
    "attribute",
    "exactness",
];

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResponse<T> {
    pub hits: Vec<SearchHit<T>>,
    pub total: usize,
    pub page: usize,
    pub total_pages: usize,
    pub elapsed_millis: u64,
    pub hits_per_page: usize,
}

impl<T> From<SearchResults<T>> for SearchResponse<T> {
    fn from(results: SearchResults<T>) -> Self {
        Self {
            hits: results.hits.into_iter().map(SearchHit::from).collect(),
            page: results.page.unwrap_or_default(),
            total: results.total_hits.unwrap_or_default(),
            total_pages: results.total_pages.unwrap_or_default(),
            elapsed_millis: results.processing_time_ms as u64,
            hits_per_page: results.hits_per_page.unwrap_or_default(),
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit<T> {
    #[serde(flatten)]
    pub document: T,
    pub matching_ranges: HashMap<String, Vec<MatchingRange>>,
}

impl<T> From<SearchResult<T>> for SearchHit<T> {
    fn from(hit: SearchResult<T>) -> Self {
        Self {
            document: hit.result,
            matching_ranges: hit
                .matches_position
                .unwrap_or_default()
                .into_iter()
                .map(|(field, ranges)| (field, ranges.into_iter().map(Into::into).collect()))
                .collect(),
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchingRange {
    pub start: usize,
    pub end: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub indices: Option<Vec<usize>>,
}

impl From<meilisearch_sdk::search::MatchRange> for MatchingRange {
    fn from(value: meilisearch_sdk::search::MatchRange) -> Self {
        MatchingRange {
            start: value.start,
            end: value.start + value.length,
            indices: value.indices,
        }
    }
}

pub struct AppState {
    search_database: SearchDatabase,
    contract_database: ContractDatabase,
    statistics: Arc<RwLock<Statistics>>,
}

impl Clone for AppState {
    fn clone(&self) -> Self {
        Self {
            search_database: self.search_database.clone(),
            contract_database: self.contract_database.clone(),
            statistics: Arc::clone(&self.statistics),
        }
    }
}

impl AppState {
    pub fn new(search_database: SearchDatabase, contract_database: ContractDatabase) -> Self {
        Self {
            search_database,
            contract_database,
            statistics: Default::default(),
        }
    }

    pub fn get_statistics(&self) -> Statistics {
        self.statistics.read().unwrap().clone()
    }

    pub async fn reload_statistics(&self) -> anyhow::Result<()> {
        self.contract_database
            .refresh_statistics_view()
            .await
            .context("Failed to refresh statistics view")?;

        let new_statistics = self
            .contract_database
            .get_statistics()
            .await
            .context("Failed to compute statistics")?;

        if let Ok(mut statistics) = self.statistics.write() {
            *statistics = new_statistics;
        }

        Ok(())
    }

    pub async fn configure_contracts_index(&self) -> anyhow::Result<()> {
        let contracts_index = self.search_database.contracts_index();

        let settings = Settings::new()
            .with_searchable_attributes([
                "id",
                "objectBriefDescription",
                "contracting.nif",
                "contracting.description",
                "contracted.nif",
                "contracted.description",
                "cpvs.code",
                "cpvs.designation",
                "executionPlaces.country.label",
                "executionPlaces.region.label",
                "executionPlaces.municipality.label",
                "contestants.nif",
                "contestants.description",
                "invitees.nif",
                "invitees.description",
                "documents.description",
                "contractingProcedureUrl",
                "procedureTypeTitle",
                "procedureTypeSubtitle",
                "contractTypeLabels",
            ])
            .with_sortable_attributes(ContractSortField::SORTABLE_ATTRIBUTES)
            .with_filterable_attributes(Filters::fields_to_meilisearch_all())
            .with_pagination(PaginationSetting {
                // this is not recommended by meilisearch docs but it is having good performance for now and it is essential for UX
                max_total_hits: 3000000,
            })
            .with_ranking_rules(RANKING_RULES);

        contracts_index
            .set_settings(&settings)
            .await
            .context("Failed to configure the contracts index")?;

        contracts_index
            .set_facet_search(false)
            .await
            .context("Failed to disable facet search for the contracts index")?;

        Ok(())
    }

    pub async fn configure_entities_index(&self) -> anyhow::Result<()> {
        let entities_index = self.search_database.entities_index();
        let settings = Settings::new()
            .with_searchable_attributes([
                "name",
                "nif",
                "otherNames",
                "location",
                "entityTypeLabel",
                "activityLabel",
            ])
            .with_sortable_attributes(EntitySortField::SORTABLE_ATTRIBUTES)
            .with_pagination(PaginationSetting {
                max_total_hits: 1000000,
            })
            .with_ranking_rules(RANKING_RULES);

        entities_index
            .set_settings(&settings)
            .await
            .context("Failed to configure the entities index")?;

        entities_index
            .set_facet_search(false)
            .await
            .context("Failed to disable facet search for the entities index")?;

        Ok(())
    }

    pub async fn search(
        &self,
        query: &str,
        filters: Option<&Filters>,
        sort: &SortBy<ContractSortField>,
        page: usize,
        hits_per_page: usize,
    ) -> AppResult<SearchResponse<SearchableContract>> {
        let filters = filters.map(Filters::to_meilisearch).unwrap_or_default();
        let filters_ref = filters.iter().map(String::as_str).collect();
        let sort = sort.to_meilisearch();
        let sort_ref: Vec<_> = sort.iter().map(String::as_str).collect();

        let results = self
            .search_database
            .contracts_index()
            .search()
            .with_query(query)
            .with_array_filter(filters_ref)
            .with_sort(&sort_ref)
            .with_page(page)
            .with_hits_per_page(hits_per_page)
            .with_show_matches_position(true)
            .execute::<SearchableContract>()
            .await?;

        Ok(results.into())
    }

    pub async fn search_entities(
        &self,
        query: &str,
        sort: &SortBy<EntitySortField>,
        page: usize,
        hits_per_page: usize,
    ) -> AppResult<SearchResponse<SearchableEntity>> {
        let sort = sort.to_meilisearch();
        let sort_ref: Vec<_> = sort.iter().map(String::as_str).collect();

        let results = self
            .search_database
            .entities_index()
            .search()
            .with_query(query)
            .with_sort(&sort_ref)
            .with_page(page)
            .with_hits_per_page(hits_per_page)
            .with_show_matches_position(true)
            .execute::<SearchableEntity>()
            .await?;

        Ok(results.into())
    }

    pub async fn get_contract(&self, id: u64) -> AppResult<Option<Contract>> {
        self.contract_database
            .get_contract(id)
            .await
            .map_err(Into::into)
    }

    pub async fn get_entity_names(&self, ids: &[String]) -> AppResult<Vec<EntityName>> {
        self.contract_database
            .get_entity_names(ids)
            .await
            .map_err(Into::into)
    }

    pub async fn get_entity(&self, id: &str) -> AppResult<Option<Entity>> {
        self.contract_database
            .get_entity(id)
            .await
            .map_err(Into::into)
    }
}
