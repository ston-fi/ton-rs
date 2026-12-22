use crate::ton_wallet::wallet_tlb::wallet_ext_msg_utils::*;
use ton_core::TLB;
use ton_core::bail_ton_core_data;
use ton_core::cell::{CellBuilder, CellParser, CellType, TonCell, TonHash};
use ton_core::errors::TonCoreError;
use ton_core::traits::tlb::{TLB, TLBPrefix};
use ton_core::types::tlb_core::TLBRef;

/// Wallet v5r1 data.
///
/// Schema: <https://github.com/ton-blockchain/wallet-contract-v5/blob/main/types.tlb#L29>
#[derive(Debug, PartialEq, Eq, Clone, TLB)]
pub struct WalletV5Data {
    pub sign_allowed: bool,
    pub seqno: u32,
    pub wallet_id: i32,
    pub public_key: TonHash,
    pub extensions: Option<TLBRef<TonCell>>,
}

impl WalletV5Data {
    /// Creates wallet data with signing enabled, sequence number zero, and no extensions.
    pub fn new(wallet_id: i32, public_key: TonHash) -> Self {
        Self {
            sign_allowed: true,
            seqno: 0,
            wallet_id,
            public_key,
            extensions: None,
        }
    }
}

/// Unsigned wallet V5R1 external-message body.
///
/// Schema: <https://github.com/ton-blockchain/wallet-contract-v5/blob/main/types.tlb>
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct WalletV5ExtMsgBody {
    pub wallet_id: i32,
    pub valid_until: u32,
    pub msg_seqno: u32,
    pub msgs_modes: Vec<u8>,
    pub msgs: Vec<TonCell>,
}

/// Unsigned wallet V5R1 internal-message body for relayed sends.
///
/// Use [`Self::read_signed`] to consume the signature of an observed request.
/// This fixed wire record can also be constructed directly for signing.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct WalletV5IntMsgBody {
    pub wallet_id: i32,
    pub valid_until: u32,
    pub msg_seqno: u32,
    /// Send modes in execution order, one for each message.
    pub msgs_modes: Vec<u8>,
    /// Relaxed message cells in execution order.
    pub msgs: Vec<TonCell>,
}

// The two signed request formats differ only in their 32-bit prefix.
macro_rules! impl_v5_msg_body {
    ($body:ident, $prefix:literal) => {
        impl TLB for $body {
            const PREFIX: TLBPrefix = TLBPrefix::new($prefix, 32);

            fn read_definition(parser: &mut CellParser) -> Result<Self, TonCoreError> {
                if parser.original_cell().cell_type() != CellType::Ordinary {
                    bail_ton_core_data!("expected ordinary V5 request cell");
                }

                let wallet_id = TLB::read(parser)?;
                let valid_until = TLB::read(parser)?;
                let msg_seqno = TLB::read(parser)?;
                let (msgs, msgs_modes) = parse_inner_request(InnerRequest::read(parser)?)?;
                Ok(Self {
                    wallet_id,
                    valid_until,
                    msg_seqno,
                    msgs_modes,
                    msgs,
                })
            }

            fn write_definition(&self, dst: &mut CellBuilder) -> Result<(), TonCoreError> {
                self.wallet_id.write(dst)?;
                self.valid_until.write(dst)?;
                self.msg_seqno.write(dst)?;
                build_inner_request(&self.msgs, &self.msgs_modes)?.write(dst)
            }
        }

        impl $body {
            /// Reads a complete request and its 64-byte signature without verifying authorization.
            ///
            /// # Errors
            /// Rejects a wrong prefix, malformed lists, more than 255 sends, extension actions,
            /// a truncated signature, and trailing bits or references.
            pub fn read_signed(parser: &mut CellParser) -> Result<(Self, Vec<u8>), TonCoreError> {
                let body = Self::read(parser)?;
                let signature = parser.read_bits(512)?;
                parser.ensure_empty()?;
                Ok((body, signature))
            }
        }
    };
}

impl_v5_msg_body!(WalletV5ExtMsgBody, 0x7369676e);
impl_v5_msg_body!(WalletV5IntMsgBody, 0x73696e74);

#[cfg(test)]
#[path = "../../tests/ton_wallet/wallet_tlb/test_wallet_v5.rs"]
mod test;
