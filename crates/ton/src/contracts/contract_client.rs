mod builder;
mod cache_stats;
pub mod contract_client_cache;

use crate::contracts::contract_client::builder::Builder;
use crate::errors::{TonError, TonResult};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use ton_core::errors::TonCoreError;
use ton_core::traits::emulation_provider::{
    EmulationProvider, EmulatorContractState, EmulatorGetMethodRequest, EmulatorGetMethodSuccess,
};
use ton_core::traits::state_provider::{ContractState, StateProvider};
use ton_core::types::{TonAddress, TxLTHash};

#[derive(Clone)]
pub struct ContractClient {
    inner: Arc<Inner>,
}

impl ContractClient {
    /// Configures a client with separate state and emulation providers.
    pub fn builder(
        state_provider: impl StateProvider,
        emulation_provider: impl EmulationProvider,
    ) -> TonResult<Builder> {
        Builder::new(Arc::new(state_provider), Arc::new(emulation_provider))
    }

    pub fn builder_shared(
        state_provider: Arc<impl StateProvider>,
        emulation_provider: Arc<impl EmulationProvider>,
    ) -> TonResult<Builder> {
        Builder::new(state_provider, emulation_provider)
    }

    /// Returns the active state provider. The builder installs a caching provider.
    /// Retain this handle as a decorator's fallback to share the cache and refresh task.
    pub fn state_provider(&self) -> Arc<dyn StateProvider> {
        self.inner.state_provider.clone()
    }

    /// Replaces the state provider on a clone. No cache or refresh task is added.
    /// Historical selection, getter time, executor and timeout are preserved.
    /// Address resolution follows [`EmulationProvider::requires_resolved_state`]
    /// unless the cursor selects historical state.
    ///
    /// ```no_run
    /// # use ton::contracts::ContractClient;
    /// fn share_state(client: &ContractClient, source: &ContractClient) -> ContractClient {
    ///     client.with_state_provider(source.state_provider())
    /// }
    /// ```
    pub fn with_state_provider(&self, provider: Arc<dyn StateProvider>) -> Self {
        let mut inner = self.inner.as_ref().clone();
        inner.state_provider = provider;
        Self { inner: Arc::new(inner) }
    }

    /// Uses another getter executor with the same state cache, timeout and observation scope.
    pub fn with_emulation_provider(&self, provider: impl EmulationProvider) -> Self {
        let mut inner = self.inner.as_ref().clone();
        inner.emulation_provider = Arc::new(provider);
        Self { inner: Arc::new(inner) }
    }

    /// Sets fallback TVM NOW on a clone without changing the state cursor.
    /// Pass `None` to restore provider-controlled time. Explicit request time wins.
    /// The provider must support request time to reproduce NOW.
    pub fn with_unix_time(&self, unix_time: Option<u32>) -> Self {
        let mut inner = self.inner.as_ref().clone();
        inner.unix_time = unix_time;
        Self { inner: Arc::new(inner) }
    }

    /// Selects state for implicit reads on a clone without changing the getter time.
    /// [`StateCursor::Latest`] restores live selection. Historical reads require
    /// [`StateProvider::load_state_at`] and never fall back to live state on error.
    /// The clone shares the original providers and their caches.
    ///
    /// Select the getter time separately with [`Self::with_unix_time`].
    /// Historical state selection alone does not reproduce transaction execution.
    ///
    /// ```no_run
    /// # use ton::contracts::{ContractClient, StateCursor};
    /// fn inspect(client: &ContractClient) -> ContractClient {
    ///     client
    ///         .with_state_cursor(StateCursor::Historical { before_lt: 1001, mc_seqno: 50 })
    ///         .with_unix_time(Some(1_700_000_000))
    /// }
    /// ```
    pub fn with_state_cursor(&self, cursor: StateCursor) -> Self {
        let mut inner = self.inner.as_ref().clone();
        inner.state_cursor = cursor;
        Self { inner: Arc::new(inner) }
    }

    pub(super) async fn load_state(
        &self,
        address: &TonAddress,
        tx_id: Option<&TxLTHash>,
    ) -> TonResult<Arc<ContractState>> {
        let provider = &self.inner.state_provider;
        if let (None, StateCursor::Historical { before_lt, mc_seqno }) = (tx_id, self.inner.state_cursor) {
            let state = provider.load_state_at(*address, before_lt, mc_seqno).await.map_err(restore_provider_error)?;
            validate_historical_state(&state, address, before_lt, mc_seqno)?;
            return Ok(Arc::new(state));
        }

        let state = provider.load_state(*address, tx_id.cloned()).await.map_err(restore_provider_error)?;
        validate_state(&state, address, tx_id)?;
        Ok(Arc::new(state))
    }

    pub(super) fn cursor_config_mc_seqno(&self) -> Option<u32> {
        match self.inner.state_cursor {
            StateCursor::Latest => None,
            StateCursor::Historical { mc_seqno, .. } => Some(mc_seqno),
        }
    }

    /// Executes a raw get-method request through the configured provider.
    /// Implicit historical reads default to the cursor's configuration height.
    /// Explicit request settings take precedence over client defaults.
    pub async fn emulate_get_method(
        &self,
        mut request: EmulatorGetMethodRequest,
    ) -> TonResult<EmulatorGetMethodSuccess> {
        if (self.inner.emulation_provider.requires_resolved_state()
            || matches!(self.inner.state_cursor, StateCursor::Historical { .. }))
            && let EmulatorContractState::Address { address, tx_id } = &request.contract_state
        {
            if tx_id.is_none() {
                request.config_mc_seqno = request.config_mc_seqno.or(self.cursor_config_mc_seqno());
            }
            request.contract_state = EmulatorContractState::Custom(self.load_state(address, tx_id.as_ref()).await?);
        }

        request.unix_time = request.unix_time.or(self.inner.unix_time);
        let success = self
            .inner
            .emulation_provider
            .emulate_get_method(request, Some(self.inner.emulation_timeout))
            .await
            .map_err(restore_provider_error)?;
        validate_emulation_success(success)
    }

    /// Returns the active state provider's cache counters.
    /// The builder's provider reports requests, load attempts (misses) and approximate
    /// entry counts for live (`state_latest`), exact (`state_by_tx`) and historical
    /// (`state_at`) reads. Coalesced requests share one load attempt.
    pub fn cache_stats(&self) -> HashMap<String, usize> {
        self.inner.state_provider.cache_stats()
    }
}

/// Selects the account state used for implicit reads on a [`ContractClient`].
/// Explicit transaction IDs and supplied snapshots keep their original identity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum StateCursor {
    /// Resolve the latest state using the configured providers.
    #[default]
    Latest,

    /// Select the last transaction satisfying both bounds using [`StateProvider::load_state_at`].
    Historical {
        /// Exclusive upper bound on the transaction's logical time.
        before_lt: u64,
        /// Inclusive masterchain inclusion height. Providers supporting historical
        /// configuration also use this height for implicit getter reads.
        mc_seqno: u32,
    },
}

fn validate_state(state: &ContractState, address: &TonAddress, tx_id: Option<&TxLTHash>) -> TonResult<()> {
    if state.address != *address || tx_id.is_some_and(|id| state.last_tx_id != *id) {
        return Err(TonError::Custom("state provider returned a different account or transaction".into()));
    }
    Ok(())
}

fn validate_historical_state(
    state: &ContractState,
    address: &TonAddress,
    before_lt: u64,
    mc_seqno: u32,
) -> TonResult<()> {
    if state.address != *address
        || u64::try_from(state.last_tx_id.lt).map_or(true, |lt| lt >= before_lt)
        || state.mc_seqno.is_none_or(|height| height > mc_seqno)
    {
        return Err(TonError::Custom("historical state selection violated the requested bounds".into()));
    }
    Ok(())
}

fn validate_emulation_success(success: EmulatorGetMethodSuccess) -> TonResult<EmulatorGetMethodSuccess> {
    if success.vm_exit_code != 0 && success.vm_exit_code != 1 {
        return Err(TonError::EmulatorEmulationError {
            vm_exit_code: Some(success.vm_exit_code),
            response_raw: success.raw_response.unwrap_or_default(),
        });
    }
    Ok(success)
}

fn restore_provider_error(error: TonCoreError) -> TonError {
    let TonCoreError::BoxedError(error) = error else {
        return TonError::TLCoreError(error);
    };
    match error.downcast::<TonError>() {
        Ok(error) => *error,
        Err(error) => TonError::TLCoreError(TonCoreError::BoxedError(error)),
    }
}

#[derive(Clone)]
struct Inner {
    state_provider: Arc<dyn StateProvider>,
    emulation_provider: Arc<dyn EmulationProvider>,
    emulation_timeout: Duration,

    unix_time: Option<u32>,
    state_cursor: StateCursor,
}

#[cfg(test)]
#[path = "../tests/contracts/test_contract_client.rs"]
mod tests;
