use crate::block_tlb::OutActionSendMsg;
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

/// Unsigned wallet v5r1 external-message body.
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

impl TLB for WalletV5ExtMsgBody {
    const PREFIX: TLBPrefix = TLBPrefix::new(0x7369676e, 32);
    fn read_definition(parser: &mut CellParser) -> Result<Self, TonCoreError> {
        let wallet_id = TLB::read(parser)?;
        let valid_until = TLB::read(parser)?;
        let msg_seqno = TLB::read(parser)?;
        let inner_request = InnerRequest::read(parser)?;
        let (msgs, msgs_modes) = parse_inner_request(inner_request)?;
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
        let inner_req = build_inner_request(&self.msgs, &self.msgs_modes)?;
        inner_req.write(dst)?;
        Ok(())
    }
}

impl WalletV5ExtMsgBody {
    /// Reads the message body followed by its signature.
    pub fn read_signed(parser: &mut CellParser) -> Result<(Self, Vec<u8>), TonCoreError> {
        let body = Self::read(parser)?;
        let signature = parser.read_bits(512)?;
        Ok((body, signature))
    }
}

/// A decoded V5R1 `internal_signed` request with only send-message actions.
///
/// The signature is wire data. Decoding does not establish authorization or execution.
/// See the [V5 schema](https://github.com/ton-blockchain/wallet-contract-v5/blob/ff2a9cdb5abe3efdba1e773e4d03a53dea1550b1/types.tlb).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct WalletV5SignedInternalRequest {
    pub wallet_id: i32,
    pub valid_until: u32,
    pub msg_seqno: u32,
    /// Sends in execution order with the original mode and relaxed message cell.
    pub actions: Vec<OutActionSendMsg>,
    pub signature: [u8; 64],
}

impl WalletV5SignedInternalRequest {
    pub const OPCODE: u32 = 0x73696e74;

    /// Decodes a complete internal request delivered by a relayer.
    ///
    /// # Errors
    /// Returns an error for a wrong prefix, malformed or oversized action list,
    /// extension actions, a truncated signature, or extra bits or references.
    pub fn from_cell(body: &TonCell) -> Result<Self, TonCoreError> {
        let mut parser = body.parser();

        if body.cell_type() != CellType::Ordinary || parser.read_num::<u32>(32)? != Self::OPCODE {
            bail_ton_core_data!("expected V5 internal_signed");
        }

        let wallet_id = TLB::read(&mut parser)?;
        let valid_until = TLB::read(&mut parser)?;
        let msg_seqno = TLB::read(&mut parser)?;
        let list = Option::<TLBRef<TonCell>>::read(&mut parser)?;

        if parser.read_bit()? {
            bail_ton_core_data!("V5 extended actions are unsupported");
        }

        let mut signature = [0; 64];
        parser.read_bits_to(512, &mut signature)?;
        parser.ensure_empty()?;

        // V5 verifies every C5 link, including the empty terminator. The
        // general OutList decoder also admits other action kinds and tails.
        let mut actions = Vec::new();
        if let Some(list) = list {
            let mut link = list.into_inner();

            while link != *TonCell::empty() {
                if actions.len() == 255 || link.cell_type() != CellType::Ordinary {
                    bail_ton_core_data!("invalid V5 send list");
                }

                let mut node = link.parser();
                let previous = node.read_next_ref()?.clone();
                actions.push(OutActionSendMsg::read(&mut node)?);
                node.ensure_empty()?;
                link = previous;
            }

            actions.reverse();
        }

        Ok(Self {
            wallet_id,
            valid_until,
            msg_seqno,
            actions,
            signature,
        })
    }
}

#[cfg(test)]
#[path = "../../tests/ton_wallet/wallet_tlb/test_wallet_v5.rs"]
mod test;
