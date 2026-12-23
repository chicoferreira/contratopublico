use std::{
    sync::{Arc, LazyLock},
    time::Duration,
};

use axum::{
    Router,
    extract::{DefaultBodyLimit, Path, State},
    middleware,
    response::IntoResponse,
    routing::{get, post},
};
use axum_extra::{
    TypedHeader,
    extract::Query,
    headers::{CacheControl, ContentType},
};
use common::{
    SearchableContract, SearchableEntity, cpv,
    db::{
        entity::{Entity, EntityName},
        statistics::Statistics,
    },
};
use garde::Validate;
use serde::Deserialize;
use tower_http::compression::CompressionLayer;

use crate::{
    access_log,
    blocklist::{Blocklist, blocklist_layer},
    contract::ContractDetails,
    error::AppError,
    extractors::{Json, ValidJson},
    filter::Filters,
    locations::location_tree,
    metrics,
    rate_limit::{RateLimit, RateLimitLayer},
    sort::{ContractSortField, EntitySortField, SortBy},
    state::{AppState, SearchResponse},
};

const MAX_BODY_SIZE: usize = 16 * 1024;
// TODO: make this configurable
const HITS_PER_PAGE: usize = 20;

pub fn router(state: AppState, blocklist: Arc<Blocklist>, rate_limits: Vec<RateLimit>) -> Router {
    Router::new()
        .merge(
            Router::new()
                .route("/api/contract/search", post(search))
                .route("/api/entity/search", post(search_entities))
                .route("/api/entity/names", get(entity_names))
                .route("/api/contract/{id}", get(contract))
                .route("/api/entity/{id}", get(entity))
                .route_layer(RateLimitLayer::new(rate_limits)),
        )
        .route("/api/statistics", get(statistics))
        .route("/api/cpvs", get(cpvs))
        .route("/api/locations", get(locations))
        .layer(DefaultBodyLimit::max(MAX_BODY_SIZE))
        .route_layer(middleware::from_fn_with_state(blocklist, blocklist_layer))
        .route_layer(middleware::from_fn(metrics::track_metrics_layer))
        .layer(CompressionLayer::new())
        .layer(middleware::from_fn(access_log::access_log_layer))
        .with_state(state)
}

#[axum::debug_handler]
pub async fn statistics(State(state): State<AppState>) -> Result<Json<Statistics>, AppError> {
    Ok(Json(state.get_statistics()))
}

#[axum::debug_handler]
pub async fn cpvs() -> impl IntoResponse {
    static CPVS_JSON: LazyLock<String> =
        LazyLock::new(|| serde_json::to_string(&cpv::CPV_DESIGNATIONS).unwrap());

    cached_json(&CPVS_JSON)
}

#[axum::debug_handler]
pub async fn locations() -> impl IntoResponse {
    static LOCATIONS_JSON: LazyLock<String> =
        LazyLock::new(|| serde_json::to_string(&location_tree()).unwrap());

    cached_json(&LOCATIONS_JSON)
}

fn cached_json(json: &'static str) -> impl IntoResponse {
    let cache_control = CacheControl::new()
        .with_public()
        .with_max_age(Duration::from_hours(30 * 24));

    (
        TypedHeader(ContentType::json()),
        TypedHeader(cache_control),
        json,
    )
}

#[derive(Debug, Deserialize, Validate)]
#[garde(allow_unvalidated)]
pub struct ContractSearchQuery {
    #[garde(length(chars, max = 512))]
    pub query: String,
    #[garde(dive)]
    pub filters: Option<Filters>,
    pub sort: Option<SortBy<ContractSortField>>,
    #[garde(range(min = 1))]
    pub page: Option<usize>,
}

#[axum::debug_handler]
pub async fn search(
    State(state): State<AppState>,
    ValidJson(query): ValidJson<ContractSearchQuery>,
) -> Result<Json<SearchResponse<SearchableContract>>, AppError> {
    let ContractSearchQuery {
        query,
        filters,
        sort,
        page,
    } = query.into_inner();

    let sort = sort.unwrap_or_default();

    let page = page.unwrap_or(1);

    let response = state
        .search(&query, filters.as_ref(), &sort, page, HITS_PER_PAGE)
        .await?;

    Ok(Json(response))
}

#[axum::debug_handler]
pub async fn search_entities(
    State(state): State<AppState>,
    ValidJson(query): ValidJson<EntitySearchQuery>,
) -> Result<Json<SearchResponse<SearchableEntity>>, AppError> {
    let EntitySearchQuery { query, sort, page } = query.into_inner();
    let sort = sort.unwrap_or_default();
    let page = page.unwrap_or(1);
    let response = state
        .search_entities(&query, &sort, page, HITS_PER_PAGE)
        .await?;
    Ok(Json(response))
}

#[derive(Debug, Deserialize, Validate)]
pub struct EntitySearchQuery {
    #[garde(length(chars, max = 512))]
    pub query: String,
    #[garde(skip)]
    pub sort: Option<SortBy<EntitySortField>>,
    #[garde(range(min = 1))]
    pub page: Option<usize>,
}

#[axum::debug_handler]
pub async fn contract(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<Option<ContractDetails>>, AppError> {
    let contract = state.get_contract(id).await?.map(ContractDetails::from);

    Ok(Json(contract))
}

#[axum::debug_handler]
pub async fn entity(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Option<Entity>>, AppError> {
    Ok(Json(state.get_entity(&id).await?))
}

#[derive(Debug, Deserialize, Validate)]
pub struct EntityNamesQuery {
    #[serde(default)]
    #[garde(length(min = 1, max = 20), inner(length(chars, max = 256)))]
    pub ids: Vec<String>,
}

#[axum::debug_handler]
pub async fn entity_names(
    State(state): State<AppState>,
    Query(query): Query<EntityNamesQuery>,
) -> Result<Json<Vec<EntityName>>, AppError> {
    query.validate()?;
    Ok(Json(state.get_entity_names(&query.ids).await?))
}
