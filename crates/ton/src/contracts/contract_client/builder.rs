use crate::contracts::ContractClient;
use crate::contracts::contract_client::contract_client_cache::CachedStateProvider;
use crate::contracts::contract_client::{Inner, StateCursor};
use crate::errors::TonResult;
use derive_setters::Setters;
use std::sync::Arc;
use std::time::Duration;
use ton_core::traits::emulation_provider::EmulationProvider;
use ton_core::traits::state_provider::StateProvider;

#[derive(Setters)]
#[setters(prefix = "with_", strip_option)]
pub struct Builder {
    #[setters(skip)]
    pub(super) state_provider: Arc<dyn StateProvider>,
    #[setters(skip)]
    pub(super) emulation_provider: Arc<dyn EmulationProvider>,
    pub(super) tvm_emulation_timeout: Duration,
    pub(super) refresh_loop_idle_on_error: Duration,
    pub(super) contract_cache_capacity: u64,
    /// Expiration for live state and latest transaction IDs. Exact and historical
    /// snapshots are retained up to the configured capacity.
    pub(super) contract_cache_ttl: Duration,
}

impl Builder {
    pub(super) fn new(
        state_provider: Arc<impl StateProvider>,
        emulation_provider: Arc<impl EmulationProvider>,
    ) -> TonResult<Self> {
        let builder = Self {
            state_provider,
            emulation_provider,
            tvm_emulation_timeout: Duration::from_secs(10),
            refresh_loop_idle_on_error: Duration::from_millis(100),
            contract_cache_capacity: 0,
            contract_cache_ttl: Duration::from_millis(0),
        };
        Ok(builder)
    }

    /// Builds the client, starting state-cache refresh when enabled.
    ///
    /// # Panics
    ///
    /// Panics if state caches are enabled outside a Tokio runtime.
    pub fn build(self) -> TonResult<ContractClient> {
        let inner = Inner {
            state_provider: Arc::new(CachedStateProvider::new(&self)),
            unix_time: None,
            state_cursor: StateCursor::Latest,
            emulation_provider: self.emulation_provider,
            emulation_timeout: self.tvm_emulation_timeout,
        };
        Ok(ContractClient { inner: Arc::new(inner) })
    }

    /// Enables 5,000 entries per cache. Live entries expire after five minutes.
    /// Exact and historical snapshots have no time limit. Emulator caches are unchanged.
    pub fn with_default_caches(mut self) -> Self {
        self.contract_cache_capacity = 5_000;
        self.contract_cache_ttl = Duration::from_secs(300);
        self
    }
}
