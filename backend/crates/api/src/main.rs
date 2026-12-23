use crate::{blocklist::Blocklist, rate_limit::RateLimit, state::AppState};
use anyhow::Context;
use clap::Parser;
use common::{
    db::{ContractDatabase, PostgresConfig},
    searchdb::{MeilisearchConfig, SearchDatabase},
};
use governor::Quota;
use jiff::fmt::friendly::SpanParser;
use reqwest::Url;
use scraper::sources::{
    base_api::{self, client::BaseApiClient},
    base_portal::{
        self, client::DEFAULT_USER_AGENT, store::Store, throttled_client::ThrottledClient,
    },
    db::RawContractDatabase,
};
use std::{io::IsTerminal, net::SocketAddr, path::PathBuf, sync::Arc, time::Duration};
use tokio::signal;
use tracing::{Level, event, info, warn};
use tracing_subscriber::EnvFilter;

mod access_log;
mod blocklist;
mod contract;
mod error;
mod extractors;
mod filter;
mod locations;
mod metrics;
mod rate_limit;
mod router;
mod sort;
mod state;
mod statistics;

#[derive(Parser)]
struct Args {
    #[clap(long, env, default_value = "0.0.0.0:3000")]
    bind_url: String,
    #[clap(long, env, default_value = "0.0.0.0:3001")]
    metrics_bind_url: String,
    #[clap(flatten)]
    meilisearch_config: MeilisearchConfig,
    #[clap(flatten)]
    postgres_config: PostgresConfig,
    #[clap(long, env)]
    no_scraper: bool,
    #[clap(flatten)]
    scraper_config: ScraperConfig,
    #[clap(long, env, default_value = "15m", value_parser = parse_duration)]
    join_interval: Duration,
    #[clap(long, env, default_value = "../data/backend/blocklist.json")]
    blocklist_path: PathBuf,
    #[clap(long, env, value_delimiter = ',')]
    rate_limits: Vec<RateLimit>,
}

#[derive(clap::Args)]
struct ScraperConfig {
    #[clap(long, env, default_value = "1m", value_parser = parse_duration)]
    scraper_interval: Duration,
    #[clap(long, env, default_value = "2s", value_parser = parse_duration)]
    base_gov_request_interval: Duration,
    #[clap(long, env, default_value = "180")]
    base_gov_max_requests_per_ip: usize,
    #[clap(long, env, default_value = "../data/scraper/saved_pages.json")]
    saved_pages_path: PathBuf,
    #[clap(long, env, value_delimiter = ',')]
    base_gov_client_proxies: Vec<Url>,
    #[clap(long, env, default_value = DEFAULT_USER_AGENT)]
    base_gov_user_agent: String,
    #[clap(long, env)]
    base_api_token: Option<String>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    init_logging();

    let args = Args::parse();

    let metrics_router = metrics::metrics_router()?;

    let blocklist = Arc::new(Blocklist::load(&args.blocklist_path)?);

    let search_db = SearchDatabase::new_from_config(args.meilisearch_config)?;
    let pool = args.postgres_config.connect().await?;
    let contract_db = ContractDatabase::new(pool.clone());

    let app_state = AppState::new(search_db.clone(), contract_db.clone());
    app_state.configure_contracts_index().await?;
    app_state.configure_entities_index().await?;

    let raw_contract_db = RawContractDatabase::new(pool.clone());
    if !args.no_scraper {
        run_scraper(raw_contract_db.clone(), args.scraper_config).await?;
    }

    let join_listener = raw_contract_db
        .get_join_queue_listener()
        .await
        .context("Failed to listen to the join queue")?;

    tokio::spawn(scraper::join::run_join_task(
        raw_contract_db,
        contract_db,
        search_db,
        join_listener,
        args.join_interval,
    ));

    tokio::spawn(statistics::run_reload_statistics_task(app_state.clone()));

    if args.rate_limits.is_empty() {
        warn!("RATE_LIMITS is not set, rate limiting is disabled");
    }

    let backend_router = router::router(app_state, blocklist, args.rate_limits)
        .into_make_service_with_connect_info::<SocketAddr>();

    let backend_listener = tokio::net::TcpListener::bind(args.bind_url)
        .await
        .context("Failed to bind backend listener")?;

    let backend_ip = backend_listener.local_addr().unwrap();
    event!(Level::INFO, "Backend listening on {backend_ip}");

    let metrics_listener = tokio::net::TcpListener::bind(args.metrics_bind_url)
        .await
        .context("Failed to bind metrics listener")?;

    let metrics_ip = metrics_listener.local_addr().unwrap();
    event!(Level::INFO, "Metrics listening on {metrics_ip}");

    let (metrics_task, backend_task) = tokio::join!(
        axum::serve(metrics_listener, metrics_router)
            .with_graceful_shutdown(shutdown_signal("metrics")),
        axum::serve(backend_listener, backend_router)
            .with_graceful_shutdown(shutdown_signal("backend")),
    );

    metrics_task.context("Failed to serve metrics")?;
    backend_task.context("Failed to serve backend")
}

async fn run_scraper(db: RawContractDatabase, config: ScraperConfig) -> anyhow::Result<()> {
    let scraper_store =
        Store::new(config.saved_pages_path).context("Failed to create scraper store")?;

    if let Some(token) = config.base_api_token {
        let client = BaseApiClient::new(token);
        tokio::spawn(base_api::scraper::run_sync_task(client, db.clone()));
    } else {
        warn!("BASE_API_TOKEN is not set, skipping the BASE API");
    }

    let client = ThrottledClient::new(
        config.base_gov_client_proxies,
        &config.base_gov_user_agent,
        Quota::with_period(config.base_gov_request_interval).unwrap(),
        config.base_gov_max_requests_per_ip,
    );

    let refetch_listener = db
        .listen_portal_refetches()
        .await
        .context("Failed to listen to the portal refetch queue")?;

    tokio::spawn(base_portal::scraper::run_scrape_task(
        client,
        scraper_store,
        db,
        refetch_listener,
        config.scraper_interval,
    ));

    Ok(())
}

fn parse_duration(s: &str) -> Result<Duration, jiff::Error> {
    SpanParser::new().parse_unsigned_duration(s)
}

fn init_logging() {
    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()));

    if std::io::stdout().is_terminal() {
        subscriber.init();
    } else {
        subscriber.json().flatten_event(true).init();
    }
}

async fn shutdown_signal(target: &str) {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    info!("Shutting down {target}...");
}
