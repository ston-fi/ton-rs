use crate::block_tlb::{OutAction, OutActionSendMsg, OutList};
use ton_core::cell::{CellBuilder, CellParser, CellType, TonCell};
use ton_core::errors::TonCoreError;
use ton_core::traits::tlb::TLB;
use ton_core::{bail_ton_core, bail_ton_core_data};

pub(super) fn write_up_to_4_msgs(
    dst: &mut CellBuilder,
    msgs: &[TonCell],
    msgs_modes: &[u8],
) -> Result<(), TonCoreError> {
    validate_msgs_count(msgs, msgs_modes, 4)?;
    for (msg, mode) in msgs.iter().zip(msgs_modes.iter()) {
        mode.write(dst)?;
        dst.write_ref(msg.to_owned())?;
    }
    Ok(())
}

pub(super) fn read_up_to_4_msgs(parser: &mut CellParser) -> Result<(Vec<u8>, Vec<TonCell>), TonCoreError> {
    let msgs_cnt = parser.refs_left();
    let mut msgs_modes = Vec::with_capacity(msgs_cnt);
    let mut msgs = Vec::with_capacity(msgs_cnt);
    for _ in 0..msgs_cnt {
        msgs_modes.push(TLB::read(parser)?);
        msgs.push(parser.read_next_ref()?.to_owned());
    }
    Ok((msgs_modes, msgs))
}
pub(super) fn validate_msgs_count(msgs: &[TonCell], msgs_modes: &[u8], max_cnt: usize) -> Result<(), TonCoreError> {
    if msgs.len() > max_cnt || msgs_modes.len() != msgs.len() {
        bail_ton_core!("wrong msgs: modes_len={}, msgs_len={}, max_len={max_cnt}", msgs_modes.len(), msgs.len());
    }
    Ok(())
}

// V5 inner request. Keep the original list cell for strict validation of every link.
// https://github.com/ton-blockchain/wallet-contract-v5/blob/ff2a9cdb5abe3efdba1e773e4d03a53dea1550b1/types.tlb
#[derive(Debug, PartialEq, Eq, Clone)]
pub(super) struct InnerRequest {
    out_actions: Option<TonCell>,
}

impl TLB for InnerRequest {
    fn read_definition(parser: &mut CellParser) -> Result<Self, TonCoreError> {
        let out_actions = if parser.read_bit()? { Some(parser.read_next_ref()?.clone()) } else { None };

        // This bit is present even when the send list is absent.
        if parser.read_bit()? {
            bail_ton_core_data!("V5 extended actions are unsupported");
        }

        Ok(Self { out_actions })
    }

    fn write_definition(&self, builder: &mut CellBuilder) -> Result<(), TonCoreError> {
        builder.write_bit(self.out_actions.is_some())?;
        if let Some(actions) = &self.out_actions {
            builder.write_ref(actions.clone())?;
        }
        builder.write_bit(false)?;
        Ok(())
    }
}

pub(super) fn parse_inner_request(request: InnerRequest) -> Result<(Vec<TonCell>, Vec<u8>), TonCoreError> {
    let Some(mut link) = request.out_actions else {
        return Ok((vec![], vec![]));
    };
    let mut msgs = Vec::new();
    let mut msgs_modes = Vec::new();

    // OutList permits other action kinds and trailing data. V5 sends require
    // ordinary, fully consumed links ending in an empty cell.
    loop {
        if link.cell_type() != CellType::Ordinary {
            bail_ton_core_data!("expected ordinary V5 send list cell");
        }

        let mut node = link.parser();
        if link.data_len_bits() == 0 {
            node.ensure_empty()?;
            break;
        }

        if msgs.len() == 255 {
            bail_ton_core_data!("V5 send list exceeds 255 actions");
        }

        let previous = node.read_next_ref()?.clone();
        let send = OutActionSendMsg::read(&mut node)?;
        node.ensure_empty()?;
        msgs.push(send.out_msg.into_inner());
        msgs_modes.push(send.mode);
        link = previous;
    }

    msgs.reverse();
    msgs_modes.reverse();
    Ok((msgs, msgs_modes))
}

pub(super) fn build_inner_request(msgs: &[TonCell], msgs_modes: &[u8]) -> Result<InnerRequest, TonCoreError> {
    validate_msgs_count(msgs, msgs_modes, 255)?;
    if msgs.is_empty() {
        return Ok(InnerRequest { out_actions: None });
    }

    let mut actions = vec![];
    for (msg, mode) in msgs.iter().zip(msgs_modes) {
        let action = OutActionSendMsg {
            mode: *mode,
            out_msg: msg.clone().into(),
        };
        actions.push(OutAction::SendMsg(action));
    }

    let out_list = OutList::new(actions);

    Ok(InnerRequest {
        out_actions: Some(out_list.to_cell()?),
    })
}

#[cfg(test)]
#[path = "../../tests/ton_wallet/wallet_tlb/test_wallet_ext_msg_utils.rs"]
mod test;
