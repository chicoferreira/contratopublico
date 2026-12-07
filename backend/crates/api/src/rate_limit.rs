use std::{
    future::Future,
    net::IpAddr,
    num::NonZeroU32,
    pin::Pin,
    str::FromStr,
    sync::Arc,
    task::{Context, Poll},
    time::{Duration, Instant},
};

use anyhow::Context as _;
use axum::{
    RequestExt,
    body::Body,
    extract::Request,
    response::{IntoResponse, Response},
};
use dashmap::DashMap;
use governor::{DefaultKeyedRateLimiter, Quota, RateLimiter};
use tower::{Layer, Service};
use tracing::warn;

use crate::{error::AppError, extractors::ClientIp};

const GC_INTERVAL: Duration = Duration::from_secs(60);
const BASE_PENALTY_DURATION: Duration = Duration::from_secs(5);
const MAX_PENALTY_DURATION: Duration = Duration::from_secs(60);
const ENTRY_MAP_TTL: Duration = Duration::from_secs(120);

#[derive(Debug)]
struct PenaltyEntry {
    until: Instant,
    map_expires_at: Instant,
    violations: u32,
}

impl PenaltyEntry {
    fn is_penalized(&self) -> bool {
        Instant::now() < self.until
    }

    fn is_expired(&self) -> bool {
        Instant::now() >= self.map_expires_at
    }
}

struct PenaltyMap {
    inner: DashMap<IpAddr, PenaltyEntry>,
}

impl PenaltyMap {
    fn new() -> Self {
        Self {
            inner: DashMap::new(),
        }
    }

    fn check(&self, ip: &IpAddr) -> bool {
        self.inner.get(ip).is_some_and(|entry| entry.is_penalized())
    }

    fn remove_expired(&self) {
        self.inner.retain(|_, entry| !entry.is_expired());
        self.inner.shrink_to_fit();
    }

    fn penalize(&self, ip: IpAddr) {
        let violations = self
            .inner
            .get(&ip)
            .filter(|e| !e.is_expired())
            .map_or(0, |e| e.violations)
            + 1;

        let duration = BASE_PENALTY_DURATION
            .saturating_mul(2u32.saturating_pow(violations - 1))
            .min(MAX_PENALTY_DURATION);

        let now = Instant::now();

        warn!(
            ip = %ip,
            violations,
            duration_secs = duration.as_secs(),
            "IP penalized for repeated rate-limit violations"
        );

        self.inner.insert(
            ip,
            PenaltyEntry {
                until: now + duration,
                map_expires_at: now + ENTRY_MAP_TTL,
                violations,
            },
        );
    }
}

#[derive(Clone, Copy)]
pub struct RateLimit(Quota);

impl FromStr for RateLimit {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> anyhow::Result<Self> {
        let (period, burst) = s
            .split_once('/')
            .context("expected <period>/<burst>, e.g. 200ms/2")?;
        let period = crate::parse_duration(period)?;
        let burst: NonZeroU32 = burst.parse()?;
        let quota = Quota::with_period(period).context("period must be greater than zero")?;
        Ok(Self(quota.allow_burst(burst)))
    }
}

#[derive(Clone)]
pub struct RateLimitLayer {
    limiters: Arc<[DefaultKeyedRateLimiter<IpAddr>]>,
    penalties: Arc<PenaltyMap>,
}

impl RateLimitLayer {
    pub fn new(rate_limits: Vec<RateLimit>) -> Self {
        let limiters = rate_limits
            .into_iter()
            .map(|RateLimit(quota)| RateLimiter::keyed(quota))
            .collect();

        let layer = Self {
            limiters,
            penalties: Arc::new(PenaltyMap::new()),
        };
        tokio::spawn(layer.clone().run_gc());
        layer
    }

    async fn run_gc(self) {
        let mut interval = tokio::time::interval(GC_INTERVAL);
        loop {
            interval.tick().await;
            for limiter in self.limiters.iter() {
                limiter.retain_recent();
                limiter.shrink_to_fit();
            }
            self.penalties.remove_expired();
        }
    }
}

impl<S> Layer<S> for RateLimitLayer {
    type Service = RateLimitService<S>;

    fn layer(&self, inner: S) -> Self::Service {
        RateLimitService {
            inner,
            layer: self.clone(),
        }
    }
}

#[derive(Clone)]
pub struct RateLimitService<S> {
    inner: S,
    layer: RateLimitLayer,
}

impl<S> Service<Request<Body>> for RateLimitService<S>
where
    S: Service<Request<Body>, Response = Response> + Clone + Send + 'static,
    S::Future: Send + 'static,
    S::Error: Send + 'static,
{
    type Response = Response;
    type Error = S::Error;
    type Future = Pin<Box<dyn Future<Output = Result<Response, S::Error>> + Send>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, mut request: Request<Body>) -> Self::Future {
        let mut inner = self.inner.clone();
        let RateLimitLayer {
            limiters,
            penalties,
        } = self.layer.clone();

        Box::pin(async move {
            let ClientIp(ip) = match request.extract_parts::<ClientIp>().await {
                Ok(ip) => ip,
                Err(e) => return Ok(e.into_response()),
            };

            if penalties.check(&ip) {
                return Ok(AppError::RateLimited.into_response());
            }

            if limiters
                .iter()
                .any(|limiter| limiter.check_key(&ip).is_err())
            {
                penalties.penalize(ip);
                return Ok(AppError::RateLimited.into_response());
            }

            inner.call(request).await
        })
    }
}
