use super::{validate_historical_state, validate_state};
use crate::contracts::contract_client::builder::Builder;
use crate::contracts::contract_client::cache_stats::CacheStats;
use crate::errors::{TonError, TonResult, preserve_ton_error};
use futures_util::future::join_all;
use moka::future::Cache;
use num_traits::Zero;
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering::{AcqRel, Acquire, Relaxed, Release};
use std::sync::{Arc, Weak};
use std::time::Duration;
use ton_core::errors::TonCoreResult;
use ton_core::traits::state_provider::{ContractState, StateProvider};
use ton_core::types::{TonAddress, TxLTHash};

pub(super) struct CachedStateProvider {
    state_provider: Arc<dyn StateProvider>,
    cache: Arc<ContractClientCache>,
}

struct ContractClientCache {
    latest_tx_cache: Cache<TonAddress, TxLTHash>,
    state_latest_cache: Cache<TonAddress, ContractState>,
    state_by_tx_cache: Cache<(TonAddress, TxLTHash), ContractState>,
    state_at_cache: Cache<(TonAddress, u64, u32), ContractState>,
    refresh_epoch: AtomicU64,
    cache_stats: CacheStats,
}

impl CachedStateProvider {
    pub(super) fn new(builder: &Builder) -> Self {
        let (contract_cache_capacity, contract_cache_ttl) =
            (builder.contract_cache_capacity, builder.contract_cache_ttl);
        let cache = Arc::new(ContractClientCache {
            latest_tx_cache: init_cache(contract_cache_capacity, contract_cache_ttl),
            state_latest_cache: init_cache(contract_cache_capacity, contract_cache_ttl),
            state_by_tx_cache: Cache::new(contract_cache_capacity),
            state_at_cache: Cache::new(contract_cache_capacity),
            refresh_epoch: AtomicU64::new(0),
            cache_stats: CacheStats::default(),
        });
        let state_provider = builder.state_provider.clone();
        if contract_cache_capacity.is_zero() {
            log::warn!("[CachedStateProvider] contract_cache_capacity == 0, recent_tx_loop won't be started");
        } else {
            tokio::spawn(recent_tx_loop(
                Arc::downgrade(&cache),
                state_provider.clone(),
                builder.refresh_loop_idle_on_error,
            ));
        }
        Self { state_provider, cache }
    }

    async fn get_or_load_contract(&self, address: &TonAddress, tx_id: Option<&TxLTHash>) -> TonResult<ContractState> {
        if let Some(tx_id) = tx_id {
            self.cache.cache_stats.state_by_tx_req.fetch_add(1, Relaxed);
            return Ok(self
                .cache
                .state_by_tx_cache
                .try_get_with((*address, tx_id.clone()), async {
                    self.cache.cache_stats.state_by_tx_miss.fetch_add(1, Relaxed);
                    self.load_contract(address, Some(tx_id.clone())).await
                })
                .await?);
        }

        self.cache.cache_stats.state_latest_req.fetch_add(1, Relaxed);
        loop {
            let refresh_epoch = self.cache.refresh_epoch.load(Acquire);
            if refresh_epoch & 1 != 0 {
                tokio::task::yield_now().await;
                continue;
            }
            let state = self
                .cache
                .state_latest_cache
                .try_get_with_by_ref(address, async {
                    self.cache.cache_stats.state_latest_miss.fetch_add(1, Relaxed);
                    // A refresh can pin the provider read to an ID while filling the live cache.
                    let latest = self.cache.latest_tx_cache.get(address).await;
                    self.load_contract(address, latest).await
                })
                .await?;

            // A load started before refresh invalidated this address can finish
            // afterwards. Discard that result instead of returning stale state.
            let transaction_changed = self
                .cache
                .latest_tx_cache
                .get(address)
                .await
                .is_some_and(|latest_tx_id| latest_tx_id != state.last_tx_id);
            let current_refresh_epoch = self.cache.refresh_epoch.load(Acquire);
            let refresh_overlapped = refresh_epoch != current_refresh_epoch || current_refresh_epoch & 1 != 0;
            if refresh_overlapped || transaction_changed {
                self.cache.state_latest_cache.invalidate(address).await;
                continue;
            }
            return Ok(state);
        }
    }

    async fn load_contract(&self, address: &TonAddress, tx_id: Option<TxLTHash>) -> TonResult<ContractState> {
        let state = self.state_provider.load_state(*address, tx_id.clone()).await?;
        validate_state(&state, address, tx_id.as_ref())?;
        Ok(state)
    }
}

#[async_trait::async_trait]
impl StateProvider for CachedStateProvider {
    fn cache_stats(&self) -> HashMap<String, usize> {
        let latest_entry_count = self.cache.state_latest_cache.entry_count() as usize;
        let by_tx_entry_count = self.cache.state_by_tx_cache.entry_count() as usize;
        let at_entry_count = self.cache.state_at_cache.entry_count() as usize;
        self.cache.cache_stats.export(latest_entry_count, by_tx_entry_count, at_entry_count)
    }

    async fn last_mc_seqno(&self) -> TonCoreResult<u32> {
        self.state_provider.last_mc_seqno().await
    }

    async fn load_latest_tx_per_address(&self, mc_seqno: u32) -> TonCoreResult<Vec<(TonAddress, TxLTHash)>> {
        self.state_provider.load_latest_tx_per_address(mc_seqno).await
    }

    async fn load_state(&self, address: TonAddress, tx_id: Option<TxLTHash>) -> TonCoreResult<ContractState> {
        self.get_or_load_contract(&address, tx_id.as_ref()).await.map_err(preserve_ton_error)
    }

    async fn load_state_at(&self, address: TonAddress, before_lt: u64, mc_seqno: u32) -> TonCoreResult<ContractState> {
        self.cache.cache_stats.state_at_req.fetch_add(1, Relaxed);
        self.cache
            .state_at_cache
            .try_get_with((address, before_lt, mc_seqno), async {
                self.cache.cache_stats.state_at_miss.fetch_add(1, Relaxed);
                let state = self.state_provider.load_state_at(address, before_lt, mc_seqno).await?;
                validate_historical_state(&state, &address, before_lt, mc_seqno)?;
                Ok::<_, TonError>(state)
            })
            .await
            .map_err(|error| preserve_ton_error(error.into()))
    }
}

async fn recent_tx_loop(
    weak_cache: Weak<ContractClientCache>,
    state_provider: Arc<dyn StateProvider>,
    idle_on_error: Duration,
) {
    log::info!("[recent_tx_loop] initializing...");
    let mut cur_mc_seqno = loop {
        if weak_cache.strong_count() == 0 {
            return;
        }
        match state_provider.last_mc_seqno().await {
            Ok(seqno) => break seqno,
            Err(err) => {
                log::warn!("[recent_tx_loop] fail to get last mc seqno: {err}");
                tokio::time::sleep(idle_on_error).await;
            },
        }
    };
    log::info!("[recent_tx_loop] started with last_mc_seqno: {cur_mc_seqno}");

    while weak_cache.strong_count() != 0 {
        let latest_tx_per_addr = match state_provider.load_latest_tx_per_address(cur_mc_seqno).await {
            Ok(latest_tx) => latest_tx,
            Err(err) => {
                log::warn!("[recent_tx_loop] fail to loading latest txs: {err}");
                tokio::time::sleep(idle_on_error).await;
                continue;
            },
        };
        log::debug!(
            "[recent_tx_loop] mc_seqno {}: loaded {} txs (last per address)",
            cur_mc_seqno,
            latest_tx_per_addr.len()
        );

        let Some(client_cache) = weak_cache.upgrade() else {
            break;
        };
        let client_cache_ref = &client_cache;
        client_cache_ref.refresh_epoch.fetch_add(1, AcqRel);
        let update_cache_futs = latest_tx_per_addr.into_iter().map(|(address, tx_id)| async move {
            client_cache_ref.latest_tx_cache.insert(address, tx_id).await;
            client_cache_ref.state_latest_cache.invalidate(&address).await;
        });
        join_all(update_cache_futs).await;
        client_cache_ref.refresh_epoch.fetch_add(1, Release);
        cur_mc_seqno += 1;
    }
    log::info!("[recent_tx_loop] completed");
}

fn init_cache<K, V>(capacity: u64, ttl: Duration) -> Cache<K, V>
where
    K: Eq + Hash + Send + Sync + 'static,
    V: Send + Sync + Clone + 'static,
{
    Cache::builder().max_capacity(capacity).time_to_live(ttl).build()
}
