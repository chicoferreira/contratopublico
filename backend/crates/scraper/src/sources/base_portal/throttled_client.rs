use std::{
    collections::VecDeque,
    sync::{
        Mutex, MutexGuard,
        atomic::{AtomicU32, Ordering},
    },
    time::Duration,
};

use anyhow::Context;
use governor::{DefaultDirectRateLimiter, Quota, RateLimiter};
use reqwest::Url;
use tokio::time::Instant;

use crate::sources::base_portal::{
    BasePortalContract,
    client::{BasePortalClient, ContractSearchResponse, ContractSort},
};

const RETRY_DELAY: Duration = Duration::from_secs(15);
const MAX_RETRY_DELAY: Duration = Duration::from_hours(1);
const IP_QUOTA_WINDOW: Duration = Duration::from_hours(1);

/// A [`BasePortalClient`] that rate limits requests and backs off exponentially after failures.
///
/// Each request goes through the proxy with the fewest requests in the last hour, so each IP
/// stays under its own quota.
pub struct ThrottledClient {
    proxies: Vec<Proxy>,
    max_requests_per_ip: usize,
    rate_limiter: DefaultDirectRateLimiter,
    consecutive_failures: AtomicU32,
}

struct Proxy {
    client: BasePortalClient,
    url: Option<Url>,
    /// The time of each request through this proxy in the last hour.
    recent_requests: Mutex<VecDeque<Instant>>,
}

impl ThrottledClient {
    /// Spaces all requests by `quota`, and sends at most `max_requests_per_ip` requests per hour
    /// through each proxy.
    ///
    /// Without proxies, every request is sent directly.
    pub fn new(
        proxy_urls: Vec<Url>,
        user_agent: &str,
        quota: Quota,
        max_requests_per_ip: usize,
    ) -> Self {
        let mut urls: Vec<_> = proxy_urls.into_iter().map(Some).collect();
        if urls.is_empty() {
            urls.push(None);
        }

        let proxies = urls
            .into_iter()
            .map(|url| Proxy {
                client: BasePortalClient::new(url.clone(), user_agent),
                url,
                recent_requests: Mutex::default(),
            })
            .collect();

        Self {
            proxies,
            max_requests_per_ip,
            rate_limiter: RateLimiter::direct(quota),
            consecutive_failures: AtomicU32::new(0),
        }
    }

    pub async fn fetch_page(
        &self,
        sort: ContractSort,
        page: usize,
        size: usize,
    ) -> anyhow::Result<ContractSearchResponse> {
        self.request(async |client| client.fetch_page(sort, page, size).await)
            .await
    }

    pub async fn get_contract_details(
        &self,
        id: u64,
    ) -> anyhow::Result<Option<BasePortalContract>> {
        self.request(async |client| client.get_contract_details(id).await)
            .await
    }

    /// Runs `request` after waiting for the backoff, the rate limit and a proxy with quota left.
    ///
    /// The backoff doubles after each consecutive failure, up to `MAX_RETRY_DELAY`.
    async fn request<T>(
        &self,
        request: impl AsyncFnOnce(&BasePortalClient) -> anyhow::Result<T>,
    ) -> anyhow::Result<T> {
        let failures = self.consecutive_failures.load(Ordering::Relaxed);
        if failures > 0 {
            let delay = RETRY_DELAY.saturating_mul(2_u32.saturating_pow(failures - 1));
            tokio::time::sleep(delay.min(MAX_RETRY_DELAY)).await;
        }
        self.rate_limiter.until_ready().await;
        let proxy = self.next_proxy().await;

        let response = request(&proxy.client).await;
        if response.is_ok() {
            self.consecutive_failures.store(0, Ordering::Relaxed);
        } else {
            self.consecutive_failures.fetch_add(1, Ordering::Relaxed);
        }

        response.with_context(|| match &proxy.url {
            Some(url) => format!("Failed through proxy {url}"),
            None => "Failed through direct connection".into(),
        })
    }

    /// Waits until the least used proxy has quota left, and counts a request on it.
    async fn next_proxy(&self) -> &Proxy {
        loop {
            let now = Instant::now();
            let proxy = self
                .proxies
                .iter()
                .min_by_key(|proxy| proxy.usage(now))
                .expect("there is always at least one proxy");

            match proxy.try_count_request(now, self.max_requests_per_ip) {
                Ok(()) => return proxy,
                Err(wait) => tokio::time::sleep(wait).await,
            }
        }
    }
}

impl Proxy {
    /// Returns how many requests were sent in the last hour and when the oldest of them was.
    fn usage(&self, now: Instant) -> (usize, Option<Instant>) {
        let requests = self.recent_requests(now);
        (requests.len(), requests.front().copied())
    }

    /// Counts a request if there were fewer than `max_requests` in the last hour, or returns how
    /// long until there are.
    fn try_count_request(&self, now: Instant, max_requests: usize) -> Result<(), Duration> {
        let mut requests = self.recent_requests(now);
        if requests.len() < max_requests {
            requests.push_back(now);
            return Ok(());
        }
        Err(IP_QUOTA_WINDOW - (now - requests[0]))
    }

    /// Returns the requests sent in the last hour, after dropping the older ones.
    fn recent_requests(&self, now: Instant) -> MutexGuard<'_, VecDeque<Instant>> {
        let mut requests = self.recent_requests.lock().unwrap();
        while requests
            .front()
            .is_some_and(|&time| now - time >= IP_QUOTA_WINDOW)
        {
            requests.pop_front();
        }
        requests
    }
}
