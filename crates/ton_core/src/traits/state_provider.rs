use crate::cell::TonHash;
use crate::errors::TonCoreResult;
use crate::types::{TonAddress, TxLTHash};
use async_trait::async_trait;
use derive_setters::Setters;
use std::collections::HashMap;
use std::sync::Arc;

/// Supplies contract state and cache-invalidation deltas.
#[async_trait]
#[rustfmt::skip]
pub trait StateProvider: Send + Sync + 'static {
    /// Provider-specific cache counters. Providers without statistics return an empty map.
    /// Decorators can forward their underlying provider's counters.
    fn cache_stats(&self) -> HashMap<String, usize> {
        HashMap::new()
    }

    async fn last_mc_seqno(&self) -> TonCoreResult<u32>;

    /// Loads the latest state or the state at the exact `tx_id`.
    /// Exact loads must return that ID in `ContractState::last_tx_id`.
    async fn load_state(&self, address: TonAddress, tx_id: Option<TxLTHash>) -> TonCoreResult<ContractState>;

    /// Same selection as [`Self::load_state`], allowing caches and decorators to
    /// return an existing snapshot. Existing providers may use the default.
    async fn load_state_shared(&self, address: TonAddress, tx_id: Option<TxLTHash>) -> TonCoreResult<Arc<ContractState>> {
        self.load_state(address, tx_id).await.map(Arc::new)
    }

    /// Selects the last account transaction strictly below `before_lt`, included
    /// no later than `mc_seqno`, and loads its post-state. Never substitute live
    /// state or a transaction outside either bound. The returned height identifies
    /// the selected transaction; the client supplies the observation height to TVM.
    /// Unsupported providers return an error; failures/missing states are not cached.
    async fn load_state_at(&self, _address: TonAddress, _before_lt: u64, _mc_seqno: u32) -> TonCoreResult<ContractState> {
        Err(crate::errors::TonCoreError::Custom("historical state selection is not supported by this provider".into()))
    }

    /// Loads the cache-invalidation delta from `mc_seqno - 1` to `mc_seqno`.
    ///
    /// `mc_seqno` must be nonzero. Each address occurs at most once, and
    /// repeated calls for the same sequence number return an equivalent delta.
    async fn load_latest_tx_per_address(&self, mc_seqno: u32) -> TonCoreResult<Vec<(TonAddress, TxLTHash)>>;
}

/// Contract state returned by a [`StateProvider`].
/// Implements Serde when the `serde` feature is enabled.
#[derive(Debug, Clone, Eq, PartialEq, Hash, Setters)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[setters(prefix = "with_", strip_option)]
#[non_exhaustive]
pub struct ContractState {
    /// Masterchain sequence number associated with the snapshot.
    pub mc_seqno: Option<u32>,
    /// Contract address.
    pub address: TonAddress,
    /// Last transaction represented by the snapshot.
    #[cfg_attr(feature = "serde", serde(with = "crate::serde::serde_tx_lt_hash_json"))]
    pub last_tx_id: TxLTHash,
    /// Contract code serialized as BOC.
    pub code_boc: Option<Arc<Vec<u8>>>,
    /// Contract data serialized as BOC.
    pub data_boc: Option<Arc<Vec<u8>>>,
    /// Frozen-state hash, when the account is frozen.
    pub frozen_hash: Option<TonHash>,
    /// Account balance in nanotons.
    pub balance: i64,
}

impl ContractState {
    /// Creates a snapshot with no masterchain, code, data, or frozen-state metadata.
    pub fn new(address: TonAddress, last_tx_id: TxLTHash, balance: i64) -> Self {
        Self {
            mc_seqno: None,
            address,
            last_tx_id,
            code_boc: None,
            data_boc: None,
            frozen_hash: None,
            balance,
        }
    }
}

#[cfg(all(test, feature = "serde"))]
#[path = "../tests/traits/test_state_provider.rs"]
mod tests;
