use super::*;
use async_trait::async_trait;
use std::sync::atomic::{AtomicUsize, Ordering};
use ton_core::cell::TonHash;
use ton_core::errors::TonCoreResult;

#[derive(Clone, Default)]
struct History {
    historical: Arc<AtomicUsize>,
    latest: Arc<AtomicUsize>,
    getters: Arc<AtomicUsize>,
    clock: Arc<AtomicUsize>,
    failures: Arc<AtomicUsize>,
    invalid: Arc<AtomicUsize>,
    refresh_started: Arc<AtomicUsize>,
    refresh: Arc<tokio::sync::Notify>,
    refreshed: Arc<tokio::sync::Notify>,
}

#[async_trait]
impl StateProvider for History {
    async fn last_mc_seqno(&self) -> TonCoreResult<u32> {
        self.refresh_started.fetch_add(1, Ordering::SeqCst);
        self.refresh.notified().await;
        Ok(50)
    }

    async fn load_latest_tx_per_address(&self, height: u32) -> TonCoreResult<Vec<(TonAddress, TxLTHash)>> {
        if height == 50 {
            return Ok(vec![(TonAddress::ZERO, TxLTHash::new(901, TonHash::ZERO))]);
        }

        // Reaching the next block means the previous delta was committed.
        self.refreshed.notify_one();
        std::future::pending().await
    }

    async fn load_state(&self, address: TonAddress, tx_id: Option<TxLTHash>) -> TonCoreResult<ContractState> {
        self.latest.fetch_add(1, Ordering::SeqCst);
        Ok(ContractState::new(address, tx_id.unwrap_or(TxLTHash::new(900, TonHash::ZERO)), 42).with_mc_seqno(900))
    }

    async fn load_state_at(&self, address: TonAddress, before_lt: u64, mc_seqno: u32) -> TonCoreResult<ContractState> {
        self.historical.fetch_add(1, Ordering::SeqCst);
        tokio::task::yield_now().await;
        if self.failures.swap(0, Ordering::SeqCst) != 0 {
            return Err(TonCoreError::Custom("retryable selection error".into()));
        }

        let mut state = ContractState::new(address, TxLTHash::new(before_lt as i64 - 1, TonHash::ZERO), 42)
            .with_mc_seqno(mc_seqno - 1);
        match self.invalid.load(Ordering::SeqCst) {
            1 => state.address.workchain = -1,
            2 => state.last_tx_id.lt = before_lt as i64,
            3 => state.mc_seqno = Some(mc_seqno + 1),
            4 => state.mc_seqno = None,
            _ => {},
        }
        Ok(state)
    }
}

#[async_trait]
impl EmulationProvider for History {
    async fn emulate_get_method(
        &self,
        request: EmulatorGetMethodRequest,
        _: Option<Duration>,
    ) -> TonCoreResult<EmulatorGetMethodSuccess> {
        self.getters.fetch_add(1, Ordering::SeqCst);
        assert!(matches!(request.contract_state, EmulatorContractState::Custom(_)));
        Ok(EmulatorGetMethodSuccess::new(
            0,
            request.unix_time.unwrap_or(self.clock.load(Ordering::SeqCst) as u32).to_be_bytes().to_vec(),
        ))
    }
}

fn history_client(provider: &History) -> ContractClient {
    ContractClient::builder(provider.clone(), provider.clone()).unwrap().with_default_caches().build().unwrap()
}

fn request() -> EmulatorGetMethodRequest {
    EmulatorGetMethodRequest::new_with_address(TonAddress::ZERO, None, 42, Arc::new(vec![]))
}

#[tokio::test]
async fn delayed_observations_reuse_state_and_time_without_affecting_live_client() {
    let provider = History::default();
    let client = history_client(&provider);
    for clock in [1, 4, 14, 44] {
        provider.clock.store(clock, Ordering::SeqCst);
        let scoped = client
            .with_state_at(StateCursor::Historical {
                before_lt: 100,
                mc_seqno: 50,
            })
            .with_get_method_time(Some(1234));
        let output = scoped.emulate_get_method(request()).await.unwrap();
        assert_eq!(output.stack_boc, 1234u32.to_be_bytes());
        assert_eq!(scoped.load_state(&TonAddress::ZERO, None).await.unwrap().mc_seqno, Some(50));
    }
    assert_eq!(provider.historical.load(Ordering::SeqCst), 1);
    assert_eq!(provider.getters.load(Ordering::SeqCst), 4);
    assert_eq!(client.load_state(&TonAddress::ZERO, None).await.unwrap().last_tx_id.lt, 900);
    assert_eq!(provider.latest.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn contexts_and_explicit_time_remain_distinct() {
    let provider = History::default();
    let client = history_client(&provider);
    for (lt, height, time) in [(100, 50, 1000), (101, 50, 1000), (100, 51, 1000), (100, 50, 1001)] {
        let scope = client
            .with_state_at(StateCursor::Historical {
                before_lt: lt,
                mc_seqno: height,
            })
            .with_get_method_time(Some(time));
        assert_eq!(scope.emulate_get_method(request()).await.unwrap().stack_boc, time.to_be_bytes());
    }
    let mut explicit = request();
    explicit.unix_time = Some(9999);
    let scope = client
        .with_state_at(StateCursor::Historical {
            before_lt: 100,
            mc_seqno: 50,
        })
        .with_get_method_time(Some(1000));
    assert_eq!(scope.emulate_get_method(explicit).await.unwrap().stack_boc, 9999u32.to_be_bytes());
    assert_eq!(provider.historical.load(Ordering::SeqCst), 3);
    assert_eq!(provider.getters.load(Ordering::SeqCst), 5);
}

#[tokio::test]
async fn getter_time_can_change_without_moving_the_state_cursor() {
    let provider = History::default();
    let client = history_client(&provider);
    let snapshot = Arc::new(ContractState::new(TonAddress::ZERO, TxLTHash::ZERO, 42));
    let supplied = EmulatorGetMethodRequest::new_with_state(snapshot, 42, Arc::new(vec![]));
    let output = client.with_get_method_time(Some(1000)).emulate_get_method(supplied).await.unwrap();
    assert_eq!(output.stack_boc, 1000u32.to_be_bytes());
    assert_eq!(provider.historical.load(Ordering::SeqCst), 0);
    assert_eq!(provider.latest.load(Ordering::SeqCst), 0);

    let scoped = client
        .with_state_at(StateCursor::Historical {
            before_lt: 100,
            mc_seqno: 50,
        })
        .with_get_method_time(Some(1000));
    let later = scoped.with_get_method_time(Some(2000));
    let unpinned_time = later.with_get_method_time(None);
    provider.clock.store(3000, Ordering::SeqCst);
    assert_eq!(unpinned_time.emulate_get_method(request()).await.unwrap().stack_boc, 3000u32.to_be_bytes());
    provider.clock.store(4000, Ordering::SeqCst);
    assert_eq!(unpinned_time.emulate_get_method(request()).await.unwrap().stack_boc, 4000u32.to_be_bytes());
    assert_eq!(later.emulate_get_method(request()).await.unwrap().stack_boc, 2000u32.to_be_bytes());
    assert_eq!(scoped.emulate_get_method(request()).await.unwrap().stack_boc, 1000u32.to_be_bytes());
    assert_eq!(provider.historical.load(Ordering::SeqCst), 1);
    assert_eq!(provider.latest.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn latest_cursor_preserves_the_getter_time_and_original_client() {
    let provider = History::default();
    let pinned = history_client(&provider).with_get_method_time(Some(1234)).with_state_at(StateCursor::Historical {
        before_lt: 100,
        mc_seqno: 50,
    });
    let latest = pinned.with_state_at(StateCursor::Latest);
    let address = TonAddress::ZERO;
    let (historical, current) = tokio::join!(pinned.load_state(&address, None), latest.load_state(&address, None));
    let current = current.unwrap();
    assert_eq!(historical.unwrap().last_tx_id.lt, 99);
    assert_eq!(current.last_tx_id.lt, 900);
    assert_eq!(provider.historical.load(Ordering::SeqCst), 1);
    assert_eq!(provider.latest.load(Ordering::SeqCst), 1);

    let supplied = EmulatorGetMethodRequest::new_with_state(current, 42, Arc::new(vec![]));
    let output = latest.emulate_get_method(supplied).await.unwrap();
    assert_eq!(output.stack_boc, 1234u32.to_be_bytes());
}

#[tokio::test]
async fn historical_selection_is_single_flight_and_errors_retry() {
    let provider = History::default();
    let client = history_client(&provider).with_state_at(StateCursor::Historical {
        before_lt: 100,
        mc_seqno: 50,
    });
    provider.failures.store(1, Ordering::SeqCst);
    assert!(client.load_state(&TonAddress::ZERO, None).await.is_err());
    let (left, right) =
        tokio::join!(client.load_state(&TonAddress::ZERO, None), client.load_state(&TonAddress::ZERO, None));
    assert_eq!(left.unwrap(), right.unwrap());
    assert_eq!(provider.historical.load(Ordering::SeqCst), 2);
    assert_eq!(provider.latest.load(Ordering::SeqCst), 0);

    let stats = client.cache_stats();
    assert_eq!(stats["state_at_req"], 3);
    assert_eq!(stats["state_at_miss"], 2);
    assert_eq!(stats["state_latest_req"], 0);
    assert_eq!(stats["state_by_tx_req"], 0);
}

#[tokio::test]
async fn shared_provider_reuses_exact_snapshots_and_historical_cache_across_clients() {
    let source = history_client(&History::default());
    let original = history_client(&History::default());
    let client = original.with_state_provider(source.state_provider());
    assert!(Arc::ptr_eq(&client.state_provider(), &source.state_provider()));
    let address = TonAddress::ZERO;
    let id = TxLTHash::new(80, TonHash::ZERO);
    let exact = source.load_state(&address, Some(&id)).await.unwrap();
    assert!(Arc::ptr_eq(&exact, &client.load_state(&address, Some(&id)).await.unwrap()));

    let scoped = client.with_state_at(StateCursor::Historical {
        before_lt: 100,
        mc_seqno: 50,
    });
    let state = scoped.load_state(&address, None).await.unwrap();
    assert_eq!(state.last_tx_id.lt, 99);
    assert_eq!(scoped.load_state(&address, None).await.unwrap(), state);

    let stats = client.cache_stats();
    assert_eq!(stats["state_at_req"], 2);
    assert_eq!(stats["state_at_miss"], 1);
    assert!(stats.contains_key("state_at_entry_count"));
    assert_eq!(stats["state_by_tx_req"], 2);
    assert_eq!(stats["state_by_tx_miss"], 1);
    assert_eq!(source.cache_stats()["state_at_req"], 2);
    assert_eq!(original.cache_stats()["state_at_req"], 0);
}

#[tokio::test]
async fn rejects_invalid_selection_without_cache_poisoning_or_live_fallback() {
    let provider = History::default();
    let client = history_client(&provider).with_state_at(StateCursor::Historical {
        before_lt: 100,
        mc_seqno: 50,
    });
    for invalid in 1..=4 {
        provider.invalid.store(invalid, Ordering::SeqCst);
        assert!(client.load_state(&TonAddress::ZERO, None).await.is_err());
    }
    provider.invalid.store(0, Ordering::SeqCst);
    assert_eq!(client.load_state(&TonAddress::ZERO, None).await.unwrap().last_tx_id.lt, 99);
    assert_eq!(provider.historical.load(Ordering::SeqCst), 5);
    assert_eq!(provider.latest.load(Ordering::SeqCst), 0);
}

struct Snapshot {
    fallback: Arc<dyn StateProvider>,
    state: Arc<ContractState>,
}

#[async_trait]
impl StateProvider for Snapshot {
    fn cache_stats(&self) -> HashMap<String, usize> {
        self.fallback.cache_stats()
    }

    async fn last_mc_seqno(&self) -> TonCoreResult<u32> {
        self.fallback.last_mc_seqno().await
    }

    async fn load_latest_tx_per_address(&self, height: u32) -> TonCoreResult<Vec<(TonAddress, TxLTHash)>> {
        self.fallback.load_latest_tx_per_address(height).await
    }

    async fn load_state(&self, address: TonAddress, tx_id: Option<TxLTHash>) -> TonCoreResult<ContractState> {
        self.load_state_shared(address, tx_id).await.map(Arc::unwrap_or_clone)
    }

    async fn load_state_shared(
        &self,
        address: TonAddress,
        tx_id: Option<TxLTHash>,
    ) -> TonCoreResult<Arc<ContractState>> {
        if tx_id.as_ref() == Some(&self.state.last_tx_id) {
            return Ok(self.state.clone());
        }
        self.fallback.load_state_shared(address, tx_id).await
    }

    async fn load_state_at(&self, _: TonAddress, _: u64, _: u32) -> TonCoreResult<ContractState> {
        Ok(self.state.as_ref().clone())
    }
}

#[tokio::test]
async fn provider_decorators_validate_identity_and_bounds_and_share_only_delegated_reads() {
    let provider = History::default();
    let client = history_client(&provider);
    let address = TonAddress::ZERO;
    let id = TxLTHash::new(80, TonHash::ZERO);
    let snapshot = Arc::new(ContractState::new(address, id.clone(), 777).with_mc_seqno(40));
    let local = client.with_state_provider(Arc::new(Snapshot {
        fallback: client.state_provider(),
        state: snapshot.clone(),
    }));
    let scope = local.with_state_at(StateCursor::Historical {
        before_lt: 100,
        mc_seqno: 50,
    });
    assert!(Arc::ptr_eq(&scope.load_state(&address, Some(&id)).await.unwrap(), &snapshot));
    assert_eq!(scope.load_state(&address, None).await.unwrap().mc_seqno, Some(50));
    assert_eq!(scope.state_provider().load_state_at(address, 100, 50).await.unwrap().mc_seqno, Some(40));
    let mut other = address;
    other.workchain = -1;
    assert!(scope.load_state(&other, Some(&id)).await.is_err());
    assert!(
        local
            .with_state_at(StateCursor::Historical {
                before_lt: 80,
                mc_seqno: 50
            })
            .load_state(&address, None)
            .await
            .is_err()
    );
    assert!(
        local
            .with_state_at(StateCursor::Historical {
                before_lt: 100,
                mc_seqno: 39
            })
            .load_state(&address, None)
            .await
            .is_err()
    );
    assert_eq!(provider.historical.load(Ordering::SeqCst), 0);
    assert_eq!(client.cache_stats()["state_by_tx_req"], 0);
    assert_eq!(client.load_state(&address, Some(&id)).await.unwrap().balance, 42);

    let (live, delegated) = tokio::join!(client.load_state(&address, None), local.load_state(&address, None));
    assert!(Arc::ptr_eq(&live.unwrap(), &delegated.unwrap()));
    assert_eq!(provider.latest.load(Ordering::SeqCst), 2);
    assert_eq!(local.cache_stats(), client.cache_stats());
    assert_eq!(local.cache_stats()["state_latest_miss"], 1);
    assert_eq!(client.cache_stats()["state_latest_req"], 2);

    let exact = EmulatorGetMethodRequest::new_with_address(address, Some(id), 42, Arc::new(vec![]));
    scope.emulate_get_method(exact).await.unwrap();
    assert_eq!(client.cache_stats()["state_by_tx_req"], 1);
}

#[tokio::test]
async fn cached_provider_preserves_inclusion_height_and_reuses_history_across_clients() {
    let provider = History::default();
    let client = history_client(&provider);
    let scope = client.with_state_at(StateCursor::Historical {
        before_lt: 100,
        mc_seqno: 50,
    });
    let address = TonAddress::ZERO;
    assert_eq!(scope.load_state(&address, None).await.unwrap().mc_seqno, Some(50));
    assert_eq!(client.state_provider().load_state_at(address, 100, 50).await.unwrap().mc_seqno, Some(49));
    assert_eq!(provider.historical.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn cache_ttl_is_inherited_unless_explicitly_overridden() {
    for retain in [false, true] {
        let provider = History::default();
        let builder = ContractClient::builder(provider.clone(), provider.clone())
            .unwrap()
            .with_default_caches()
            .with_contract_cache_ttl(Duration::ZERO);
        let builder = if retain { builder.with_historical_cache_ttl(None) } else { builder };
        let client = builder.build().unwrap();
        let scope = client.with_state_at(StateCursor::Historical {
            before_lt: 100,
            mc_seqno: 50,
        });
        for _ in 0..2 {
            scope.load_state(&TonAddress::ZERO, None).await.unwrap();
            scope.load_state(&TonAddress::ZERO, Some(&TxLTHash::new(80, TonHash::ZERO))).await.unwrap();
            client.load_state(&TonAddress::ZERO, None).await.unwrap();
        }
        assert_eq!(provider.historical.load(Ordering::SeqCst), if retain { 1 } else { 2 });
        assert_eq!(provider.latest.load(Ordering::SeqCst), if retain { 3 } else { 4 });
    }
}

#[tokio::test]
async fn decorated_provider_keeps_one_refresh_loop_and_isolates_warm_cache_entries() {
    let source = History::default();
    let client = history_client(&source);
    let address = TonAddress::ZERO;
    let id = TxLTHash::new(80, TonHash::ZERO);
    let original = client.load_state(&address, Some(&id)).await.unwrap();
    let live = client.load_state(&address, None).await.unwrap();
    assert_eq!(live.last_tx_id.lt, 900);

    let local = Arc::new(ContractState::new(address, id.clone(), 777).with_mc_seqno(40));
    let decorated = client.with_state_provider(Arc::new(Snapshot {
        fallback: client.state_provider(),
        state: local.clone(),
    }));
    let second = decorated.with_state_provider(Arc::new(Snapshot {
        fallback: decorated.state_provider(),
        state: Arc::new(ContractState::new(address, TxLTHash::new(81, TonHash::ZERO), 888)),
    }));

    assert!(Arc::ptr_eq(&second.load_state(&address, Some(&id)).await.unwrap(), &local));
    assert!(Arc::ptr_eq(&client.load_state(&address, Some(&id)).await.unwrap(), &original));
    assert_eq!(client.cache_stats()["state_by_tx_miss"], 1);
    drop(client);
    drop(decorated);

    source.refresh.notify_one();
    tokio::time::timeout(Duration::from_secs(2), source.refreshed.notified()).await.unwrap();
    let refreshed =
        tokio::time::timeout(Duration::from_secs(2), second.load_state(&address, None)).await.unwrap().unwrap();
    assert_eq!(refreshed.last_tx_id.lt, 901);
    let stats = second.cache_stats();
    assert_eq!(stats["state_latest_req"], 2);
    assert_eq!(stats["state_latest_miss"], 2);
    assert_eq!(stats["state_by_tx_req"], 2);
    assert_eq!(stats["state_by_tx_miss"], 1);
    assert_eq!(source.refresh_started.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn replacement_provider_owns_its_statistics_and_leaves_the_original_cache_untouched() {
    let source = History::default();
    let client = history_client(&source);
    let fallback = client.state_provider();
    assert!(Arc::ptr_eq(&fallback, &client.clone().state_provider()));
    let replacement = History::default();
    let local = client.with_state_provider(Arc::new(replacement.clone()));
    assert!(local.cache_stats().is_empty());
    assert!(local.state_provider().cache_stats().is_empty());

    local.load_state(&TonAddress::ZERO, None).await.unwrap();
    assert_eq!(replacement.latest.load(Ordering::SeqCst), 1);
    assert_eq!(source.latest.load(Ordering::SeqCst), 0);
    assert_eq!(client.cache_stats()["state_latest_req"], 0);
    assert_eq!(client.cache_stats(), fallback.cache_stats());
}
