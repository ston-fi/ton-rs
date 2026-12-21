use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use ton_core::cell::TonHash;
use ton_core::errors::{TonCoreError, TonCoreResult};
use ton_core::traits::emulation_provider::{
    EmulationProvider, EmulatorContractState, EmulatorGetMethodRequest, EmulatorGetMethodSuccess,
};
use ton_core::traits::state_provider::{ContractState, StateProvider};
use ton_core::types::{TonAddress, TxLTHash};

use crate::block_tlb::TVMStack;
use crate::contracts::{ContractClient, StateCursor, TonContract};
use crate::errors::TonError;

const TIMEOUT: Duration = Duration::from_secs(7);

struct RecordingStateProvider {
    state: Arc<ContractState>,
    calls: Arc<AtomicUsize>,
}

#[async_trait]
impl StateProvider for RecordingStateProvider {
    async fn last_mc_seqno(&self) -> TonCoreResult<u32> {
        panic!("state cache refresh is disabled")
    }

    async fn load_state(&self, address: TonAddress, tx_id: Option<TxLTHash>) -> TonCoreResult<ContractState> {
        assert_eq!(address, self.state.address);
        assert_eq!(tx_id, Some(self.state.last_tx_id.clone()));
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok((*self.state).clone())
    }

    async fn load_latest_tx_per_address(&self, _: u32) -> TonCoreResult<Vec<(TonAddress, TxLTHash)>> {
        panic!("state cache refresh is disabled")
    }
}

struct RecordingEmulationProvider {
    resolve: bool,
    supplied: bool,
    state: Arc<ContractState>,
    exit_code: i32,
}

#[async_trait]
impl EmulationProvider for RecordingEmulationProvider {
    fn requires_resolved_state(&self) -> bool {
        self.resolve
    }

    async fn emulate_get_method(
        &self,
        request: EmulatorGetMethodRequest,
        timeout: Option<Duration>,
    ) -> TonCoreResult<EmulatorGetMethodSuccess> {
        assert_eq!(timeout, Some(TIMEOUT));
        assert_eq!(request.method_id, 42);
        assert_eq!(*request.stack_boc, vec![1, 2, 3]);
        match request.contract_state {
            EmulatorContractState::Custom(state) => {
                assert!(self.resolve || self.supplied);
                assert_eq!(*state, *self.state);
                if self.supplied {
                    assert!(Arc::ptr_eq(&state, &self.state));
                }
            },
            EmulatorContractState::Address { address, tx_id } => {
                assert!(!self.resolve && !self.supplied);
                assert_eq!(address, self.state.address);
                assert_eq!(tx_id, Some(self.state.last_tx_id.clone()));
            },
            _ => panic!("unexpected state variant"),
        }
        Ok(EmulatorGetMethodSuccess::new(self.exit_code, vec![0xff]).with_diagnostic(
            Some("vm log".into()),
            12,
            "provider diagnostics".into(),
        ))
    }
}

#[tokio::test]
async fn test_raw_execution_resolves_only_address_requests_when_required() -> anyhow::Result<()> {
    for resolve in [false, true] {
        for supplied in [false, true] {
            for exit_code in [0, 1, 6] {
                let state = Arc::new(ContractState::new(TonAddress::ZERO, TxLTHash::new(123, TonHash::ZERO), 456));
                let calls = Arc::new(AtomicUsize::new(0));
                let client = ContractClient::builder(
                    RecordingStateProvider {
                        state: state.clone(),
                        calls: calls.clone(),
                    },
                    RecordingEmulationProvider {
                        resolve,
                        supplied,
                        state: state.clone(),
                        exit_code,
                    },
                )?
                .with_tvm_emulation_timeout(TIMEOUT)
                .build()?;
                let stack = Arc::new(vec![1, 2, 3]);
                let request = if supplied {
                    EmulatorGetMethodRequest::new_with_state(state, 42, stack)
                } else {
                    EmulatorGetMethodRequest::new_with_address(state.address, Some(state.last_tx_id.clone()), 42, stack)
                };
                let response = client.emulate_get_method(request).await;
                assert_eq!(calls.load(Ordering::SeqCst), usize::from(resolve && !supplied));
                if exit_code == 6 {
                    assert!(matches!(response, Err(TonError::EmulatorEmulationError {
                        vm_exit_code: Some(6), response_raw,
                    }) if response_raw == "provider diagnostics"));
                } else {
                    let response = response?;
                    assert_eq!(response.vm_exit_code, exit_code);
                    assert_eq!(response.stack_boc, vec![0xff]);
                    assert_eq!(response.vm_log.as_deref(), Some("vm log"));
                    assert_eq!(response.gas_used, Some(12));
                    assert_eq!(response.raw_response.as_deref(), Some("provider diagnostics"));
                }
            }
        }
    }
    Ok(())
}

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

fn history_client(provider: &History) -> crate::errors::TonResult<ContractClient> {
    ContractClient::builder(provider.clone(), provider.clone())?.with_default_caches().build()
}

fn request() -> EmulatorGetMethodRequest {
    EmulatorGetMethodRequest::new_with_address(TonAddress::ZERO, None, 42, Arc::new(vec![]))
}

#[tokio::test]
async fn test_delayed_observations_reuse_state_and_time_without_affecting_live_client() -> anyhow::Result<()> {
    let provider = History::default();
    let client = history_client(&provider)?;
    for clock in [1, 4, 14, 44] {
        provider.clock.store(clock, Ordering::SeqCst);
        let scoped = client
            .with_state_cursor(StateCursor::Historical {
                before_lt: 100,
                mc_seqno: 50,
            })
            .with_unix_time(Some(1234));
        let output = scoped.emulate_get_method(request()).await?;
        assert_eq!(output.stack_boc, 1234u32.to_be_bytes());
        assert_eq!(scoped.load_state(&TonAddress::ZERO, None).await?.mc_seqno, Some(49));
    }
    assert_eq!(provider.historical.load(Ordering::SeqCst), 1);
    assert_eq!(provider.getters.load(Ordering::SeqCst), 4);
    assert_eq!(client.load_state(&TonAddress::ZERO, None).await?.last_tx_id.lt, 900);
    assert_eq!(provider.latest.load(Ordering::SeqCst), 1);
    Ok(())
}

#[tokio::test]
async fn test_contexts_and_explicit_time_remain_distinct() -> anyhow::Result<()> {
    let provider = History::default();
    let client = history_client(&provider)?;
    for (lt, height, time) in [(100, 50, 1000), (101, 50, 1000), (100, 51, 1000), (100, 50, 1001)] {
        let scope = client
            .with_state_cursor(StateCursor::Historical {
                before_lt: lt,
                mc_seqno: height,
            })
            .with_unix_time(Some(time));
        assert_eq!(scope.emulate_get_method(request()).await?.stack_boc, time.to_be_bytes());
    }
    let mut explicit = request();
    explicit.unix_time = Some(9999);
    let scope = client
        .with_state_cursor(StateCursor::Historical {
            before_lt: 100,
            mc_seqno: 50,
        })
        .with_unix_time(Some(1000));
    assert_eq!(scope.emulate_get_method(explicit).await?.stack_boc, 9999u32.to_be_bytes());
    assert_eq!(provider.historical.load(Ordering::SeqCst), 3);
    assert_eq!(provider.getters.load(Ordering::SeqCst), 5);
    Ok(())
}

#[tokio::test]
async fn test_getter_time_can_change_without_moving_the_state_cursor() -> anyhow::Result<()> {
    let provider = History::default();
    let client = history_client(&provider)?;
    let snapshot = Arc::new(ContractState::new(TonAddress::ZERO, TxLTHash::ZERO, 42));
    let supplied = EmulatorGetMethodRequest::new_with_state(snapshot, 42, Arc::new(vec![]));
    let output = client.with_unix_time(Some(1000)).emulate_get_method(supplied).await?;
    assert_eq!(output.stack_boc, 1000u32.to_be_bytes());
    assert_eq!(provider.historical.load(Ordering::SeqCst), 0);
    assert_eq!(provider.latest.load(Ordering::SeqCst), 0);

    let scoped = client
        .with_state_cursor(StateCursor::Historical {
            before_lt: 100,
            mc_seqno: 50,
        })
        .with_unix_time(Some(1000));
    let later = scoped.with_unix_time(Some(2000));
    let unpinned_time = later.with_unix_time(None);
    provider.clock.store(3000, Ordering::SeqCst);
    assert_eq!(unpinned_time.emulate_get_method(request()).await?.stack_boc, 3000u32.to_be_bytes());
    provider.clock.store(4000, Ordering::SeqCst);
    assert_eq!(unpinned_time.emulate_get_method(request()).await?.stack_boc, 4000u32.to_be_bytes());
    assert_eq!(later.emulate_get_method(request()).await?.stack_boc, 2000u32.to_be_bytes());
    assert_eq!(scoped.emulate_get_method(request()).await?.stack_boc, 1000u32.to_be_bytes());
    assert_eq!(provider.historical.load(Ordering::SeqCst), 1);
    assert_eq!(provider.latest.load(Ordering::SeqCst), 0);
    Ok(())
}

#[tokio::test]
async fn test_latest_cursor_preserves_the_getter_time_and_original_client() -> anyhow::Result<()> {
    let provider = History::default();
    let pinned = history_client(&provider)?.with_unix_time(Some(1234)).with_state_cursor(StateCursor::Historical {
        before_lt: 100,
        mc_seqno: 50,
    });
    let latest = pinned.with_state_cursor(StateCursor::Latest);
    let address = TonAddress::ZERO;
    let (historical, current) = tokio::join!(pinned.load_state(&address, None), latest.load_state(&address, None));
    let current = current?;
    assert_eq!(historical?.last_tx_id.lt, 99);
    assert_eq!(current.last_tx_id.lt, 900);
    assert_eq!(provider.historical.load(Ordering::SeqCst), 1);
    assert_eq!(provider.latest.load(Ordering::SeqCst), 1);

    let supplied = EmulatorGetMethodRequest::new_with_state(current, 42, Arc::new(vec![]));
    let output = latest.emulate_get_method(supplied).await?;
    assert_eq!(output.stack_boc, 1234u32.to_be_bytes());
    Ok(())
}

#[tokio::test]
async fn test_historical_selection_is_single_flight_and_errors_retry() -> anyhow::Result<()> {
    let provider = History::default();
    let client = history_client(&provider)?.with_state_cursor(StateCursor::Historical {
        before_lt: 100,
        mc_seqno: 50,
    });
    provider.failures.store(1, Ordering::SeqCst);
    assert!(client.load_state(&TonAddress::ZERO, None).await.is_err());
    let (left, right) =
        tokio::join!(client.load_state(&TonAddress::ZERO, None), client.load_state(&TonAddress::ZERO, None));
    assert_eq!(left?, right?);
    assert_eq!(provider.historical.load(Ordering::SeqCst), 2);
    assert_eq!(provider.latest.load(Ordering::SeqCst), 0);

    let stats = client.cache_stats();
    assert_eq!(stats["state_at_req"], 3);
    assert_eq!(stats["state_at_miss"], 2);
    assert_eq!(stats["state_latest_req"], 0);
    assert_eq!(stats["state_by_tx_req"], 0);
    Ok(())
}

#[tokio::test]
async fn test_shared_provider_reuses_exact_snapshots_and_historical_cache_across_clients() -> anyhow::Result<()> {
    let source = history_client(&History::default())?;
    let original = history_client(&History::default())?;
    let client = original.with_state_provider(source.state_provider());
    assert!(Arc::ptr_eq(&client.state_provider(), &source.state_provider()));
    let address = TonAddress::ZERO;
    let id = TxLTHash::new(80, TonHash::ZERO);
    let exact = source.load_state(&address, Some(&id)).await?;
    assert_eq!(exact, client.load_state(&address, Some(&id)).await?);

    let scoped = client.with_state_cursor(StateCursor::Historical {
        before_lt: 100,
        mc_seqno: 50,
    });
    let state = scoped.load_state(&address, None).await?;
    assert_eq!(state.last_tx_id.lt, 99);
    assert_eq!(scoped.load_state(&address, None).await?, state);

    let stats = client.cache_stats();
    assert_eq!(stats["state_at_req"], 2);
    assert_eq!(stats["state_at_miss"], 1);
    assert!(stats.contains_key("state_at_entry_count"));
    assert_eq!(stats["state_by_tx_req"], 2);
    assert_eq!(stats["state_by_tx_miss"], 1);
    assert_eq!(source.cache_stats()["state_at_req"], 2);
    assert_eq!(original.cache_stats()["state_at_req"], 0);
    Ok(())
}

#[tokio::test]
async fn test_rejects_invalid_selection_without_cache_poisoning_or_live_fallback() -> anyhow::Result<()> {
    let provider = History::default();
    let client = history_client(&provider)?.with_state_cursor(StateCursor::Historical {
        before_lt: 100,
        mc_seqno: 50,
    });
    for invalid in 1..=4 {
        provider.invalid.store(invalid, Ordering::SeqCst);
        assert!(client.load_state(&TonAddress::ZERO, None).await.is_err());
    }
    provider.invalid.store(0, Ordering::SeqCst);
    assert_eq!(client.load_state(&TonAddress::ZERO, None).await?.last_tx_id.lt, 99);
    assert_eq!(provider.historical.load(Ordering::SeqCst), 5);
    assert_eq!(provider.latest.load(Ordering::SeqCst), 0);
    Ok(())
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
        if tx_id.as_ref() == Some(&self.state.last_tx_id) {
            return Ok(self.state.as_ref().clone());
        }
        self.fallback.load_state(address, tx_id).await
    }

    async fn load_state_at(&self, _: TonAddress, _: u64, _: u32) -> TonCoreResult<ContractState> {
        Ok(self.state.as_ref().clone())
    }
}

#[tokio::test]
async fn test_provider_decorators_validate_identity_and_bounds_and_share_only_delegated_reads() -> anyhow::Result<()> {
    let provider = History::default();
    let client = history_client(&provider)?;
    let address = TonAddress::ZERO;
    let id = TxLTHash::new(80, TonHash::ZERO);
    let snapshot = Arc::new(ContractState::new(address, id.clone(), 777).with_mc_seqno(40));
    let local = client.with_state_provider(Arc::new(Snapshot {
        fallback: client.state_provider(),
        state: snapshot.clone(),
    }));
    let scope = local.with_state_cursor(StateCursor::Historical {
        before_lt: 100,
        mc_seqno: 50,
    });
    assert_eq!(scope.load_state(&address, Some(&id)).await?, snapshot);
    assert_eq!(scope.load_state(&address, None).await?.mc_seqno, Some(40));
    assert_eq!(scope.state_provider().load_state_at(address, 100, 50).await?.mc_seqno, Some(40));
    let mut other = address;
    other.workchain = -1;
    assert!(scope.load_state(&other, Some(&id)).await.is_err());
    assert!(
        local
            .with_state_cursor(StateCursor::Historical {
                before_lt: 80,
                mc_seqno: 50
            })
            .load_state(&address, None)
            .await
            .is_err()
    );
    assert!(
        local
            .with_state_cursor(StateCursor::Historical {
                before_lt: 100,
                mc_seqno: 39
            })
            .load_state(&address, None)
            .await
            .is_err()
    );
    assert_eq!(provider.historical.load(Ordering::SeqCst), 0);
    assert_eq!(client.cache_stats()["state_by_tx_req"], 0);
    assert_eq!(client.load_state(&address, Some(&id)).await?.balance, 42);

    let (live, delegated) = tokio::join!(client.load_state(&address, None), local.load_state(&address, None));
    assert_eq!(live?, delegated?);
    assert_eq!(provider.latest.load(Ordering::SeqCst), 2);
    assert_eq!(local.cache_stats(), client.cache_stats());
    assert_eq!(local.cache_stats()["state_latest_miss"], 1);
    assert_eq!(client.cache_stats()["state_latest_req"], 2);

    let exact = EmulatorGetMethodRequest::new_with_address(address, Some(id), 42, Arc::new(vec![]));
    scope.emulate_get_method(exact).await?;
    assert_eq!(client.cache_stats()["state_by_tx_req"], 1);
    Ok(())
}

#[tokio::test]
async fn test_cached_provider_preserves_inclusion_height_and_reuses_history_across_clients() -> anyhow::Result<()> {
    let provider = History::default();
    let client = history_client(&provider)?;
    let scope = client.with_state_cursor(StateCursor::Historical {
        before_lt: 100,
        mc_seqno: 50,
    });
    let address = TonAddress::ZERO;
    assert_eq!(scope.load_state(&address, None).await?.mc_seqno, Some(49));
    assert_eq!(client.state_provider().load_state_at(address, 100, 50).await?.mc_seqno, Some(49));
    assert_eq!(provider.historical.load(Ordering::SeqCst), 1);
    Ok(())
}

#[tokio::test]
async fn test_only_live_reads_expire_and_zero_capacity_disables_all_caches() -> anyhow::Result<()> {
    for capacity in [0, 100] {
        let provider = History::default();
        let builder = ContractClient::builder(provider.clone(), provider.clone())?
            .with_contract_cache_capacity(capacity)
            .with_contract_cache_ttl(Duration::ZERO);
        let client = builder.build()?;
        let scope = client.with_state_cursor(StateCursor::Historical {
            before_lt: 100,
            mc_seqno: 50,
        });
        for _ in 0..2 {
            scope.load_state(&TonAddress::ZERO, None).await?;
            scope.load_state(&TonAddress::ZERO, Some(&TxLTHash::new(80, TonHash::ZERO))).await?;
            client.load_state(&TonAddress::ZERO, None).await?;
        }
        assert_eq!(provider.historical.load(Ordering::SeqCst), if capacity > 0 { 1 } else { 2 });
        assert_eq!(provider.latest.load(Ordering::SeqCst), if capacity > 0 { 3 } else { 4 });
    }
    Ok(())
}

#[tokio::test]
async fn test_decorated_provider_keeps_one_refresh_loop_and_isolates_warm_cache_entries() -> anyhow::Result<()> {
    let source = History::default();
    let client = history_client(&source)?;
    let address = TonAddress::ZERO;
    let id = TxLTHash::new(80, TonHash::ZERO);
    let original = client.load_state(&address, Some(&id)).await?;
    let live = client.load_state(&address, None).await?;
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

    assert_eq!(second.load_state(&address, Some(&id)).await?, local);
    assert_eq!(client.load_state(&address, Some(&id)).await?, original);
    assert_eq!(client.cache_stats()["state_by_tx_miss"], 1);
    drop(client);
    drop(decorated);

    source.refresh.notify_one();
    tokio::time::timeout(Duration::from_secs(2), source.refreshed.notified()).await?;
    let refreshed = tokio::time::timeout(Duration::from_secs(2), second.load_state(&address, None)).await??;
    assert_eq!(refreshed.last_tx_id.lt, 901);
    let stats = second.cache_stats();
    assert_eq!(stats["state_latest_req"], 2);
    assert_eq!(stats["state_latest_miss"], 2);
    assert_eq!(stats["state_by_tx_req"], 2);
    assert_eq!(stats["state_by_tx_miss"], 1);
    assert_eq!(source.refresh_started.load(Ordering::SeqCst), 1);
    Ok(())
}

#[tokio::test]
async fn test_replacement_provider_owns_its_statistics_and_leaves_the_original_cache_untouched() -> anyhow::Result<()> {
    let source = History::default();
    let client = history_client(&source)?;
    let fallback = client.state_provider();
    assert!(Arc::ptr_eq(&fallback, &client.clone().state_provider()));
    let replacement = History::default();
    let local = client.with_state_provider(Arc::new(replacement.clone()));
    assert!(local.cache_stats().is_empty());
    assert!(local.state_provider().cache_stats().is_empty());

    local.load_state(&TonAddress::ZERO, None).await?;
    assert_eq!(replacement.latest.load(Ordering::SeqCst), 1);
    assert_eq!(source.latest.load(Ordering::SeqCst), 0);
    assert_eq!(client.cache_stats()["state_latest_req"], 0);
    assert_eq!(client.cache_stats(), fallback.cache_stats());
    Ok(())
}

struct CheckConfig {
    inclusion: u32,
    config: Option<u32>,
}

#[async_trait]
impl EmulationProvider for CheckConfig {
    async fn emulate_get_method(
        &self,
        request: EmulatorGetMethodRequest,
        _: Option<Duration>,
    ) -> TonCoreResult<EmulatorGetMethodSuccess> {
        let EmulatorContractState::Custom(state) = request.contract_state else {
            return Err(TonCoreError::Custom("expected a resolved snapshot".into()));
        };
        assert_eq!(state.mc_seqno, Some(self.inclusion));
        assert_eq!(request.config_mc_seqno, self.config);
        Ok(EmulatorGetMethodSuccess::new(0, request.stack_boc.as_ref().clone()))
    }
}

#[tokio::test]
async fn test_getter_configuration_is_independent_of_snapshot_inclusion() -> anyhow::Result<()> {
    crate::ton_contract!(TestContract);
    let client = history_client(&History::default())?.with_state_cursor(StateCursor::Historical {
        before_lt: 100,
        mc_seqno: 50,
    });
    let address = TonAddress::ZERO;
    let input = TVMStack::default();
    let implicit = TestContract::new(
        &client.with_emulation_provider(CheckConfig {
            inclusion: 49,
            config: Some(50),
        }),
        &address,
        None,
    );
    let _: TVMStack = implicit.emulate_get_method("get_data", &input).await?;
    let snapshot = implicit.load_state().await?;
    assert_eq!(snapshot.mc_seqno, Some(49));
    let reads = client.cache_stats()["state_at_req"];
    let _: TVMStack = implicit.emulate_get_method("get_data", &input).await?;
    assert_eq!(client.cache_stats()["state_at_req"], reads);

    let supplied = TestContract::from_state(
        client.with_emulation_provider(CheckConfig {
            inclusion: 49,
            config: None,
        }),
        snapshot.clone(),
    );
    let _: TVMStack = supplied.emulate_get_method("get_data", &input).await?;
    let exact = TestContract::new(
        &client.with_emulation_provider(CheckConfig {
            inclusion: 900,
            config: None,
        }),
        &address,
        Some(TxLTHash::new(900, TonHash::ZERO)),
    );
    let _: TVMStack = exact.emulate_get_method("get_data", &input).await?;
    exact.load_state().await?;
    let _: TVMStack = exact.emulate_get_method("get_data", &input).await?;

    let mut explicit = request();
    explicit.config_mc_seqno = Some(52);
    client
        .with_emulation_provider(CheckConfig {
            inclusion: 49,
            config: Some(52),
        })
        .emulate_get_method(explicit)
        .await?;
    Ok(())
}
