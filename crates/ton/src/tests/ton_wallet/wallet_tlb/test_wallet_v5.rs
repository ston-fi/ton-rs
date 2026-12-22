use super::*;
use crate::block_tlb::Msg;
use crate::ton_wallet::{WALLET_V5R1_ID_DEFAULT, WALLET_V5R1_ID_DEFAULT_TESTNET};
use std::str::FromStr;
use ton_core::cell::TonCell;

#[test]
fn test_wallet_data_v5() -> anyhow::Result<()> {
    // https://tonviewer.com/UQDwj2jGHWEbPpDf0I2qktDwqtv6tBCfBVNH9gJEnM-QmHDa
    let src_boc_hex = "b5ee9c7241010101002b00005180000000bfffff88e5f9bbe4db9b026385fb9a446ee75d0a7bb1dd77956387b468eb01950900a4fa20cbe13a2a";
    let wallet_data = WalletV5Data::from_boc_hex(src_boc_hex)?;
    assert_eq!(wallet_data.seqno, 1);
    assert_eq!(wallet_data.wallet_id, WALLET_V5R1_ID_DEFAULT);
    assert_eq!(
        wallet_data.public_key,
        TonHash::from_str("cbf377c9b73604c70bf73488ddceba14f763baef2ac70f68d1d6032a120149f4")?
    );
    assert_eq!(wallet_data.extensions, None);

    let serial_boc_hex = wallet_data.to_boc_hex_extra(true)?;
    assert_eq!(src_boc_hex, serial_boc_hex);
    let restored = WalletV5Data::from_boc_hex(&serial_boc_hex)?;
    assert_eq!(wallet_data, restored);
    Ok(())
}

#[test]
fn test_wallet_data_v5_testnet() -> anyhow::Result<()> {
    let src_boc_hex =
        "b5ee9c7201010101002b000051800000013ffffffed2b31b23dbe5144a626b9d5d1d4208e36d97e4adb472d42c073bfff85b3107e4a0";
    let wallet_data = WalletV5Data::from_boc_hex(src_boc_hex)?;
    assert_eq!(wallet_data.seqno, 2);
    assert_eq!(wallet_data.wallet_id, WALLET_V5R1_ID_DEFAULT_TESTNET);
    Ok(())
}

#[test]
fn test_wallet_ext_msg_body_v5() -> anyhow::Result<()> {
    // https://tonviewer.com/transaction/b4c5eddc52d0e23dafb2da6d022a5b6ae7eba52876fa75d32b2a95fa30c7e2f0
    let body_signed_cell = TonCell::from_boc_hex(
        "b5ee9c720101040100940001a17369676e7fffff11ffffffff00000000bc04889cb28b36a3a00810e363a413763ec34860bf0fce552c5d36e37289fafd442f1983d740f92378919d969dd530aec92d258a0779fb371d4659f10ca1b3826001020a0ec3c86d030302006642007847b4630eb08d9f486fe846d5496878556dfd5a084f82a9a3fb01224e67c84c187a1200000000000000000000000000000000",
    )?;
    let mut parser = body_signed_cell.parser();
    parser.read_bits(body_signed_cell.data_len_bits() - 512)?;
    let sign = parser.read_bits(512)?;

    let body = WalletV5ExtMsgBody::read_signed(&mut body_signed_cell.parser())?.0;

    assert_eq!(body.wallet_id, WALLET_V5R1_ID_DEFAULT);
    assert_eq!(body.valid_until, 4294967295);
    assert_eq!(body.msg_seqno, 0);
    assert_eq!(body.msgs_modes, vec![3]);
    assert_eq!(body.msgs.len(), 1);

    let mut signed_builder = TonCell::builder();
    signed_builder.write_cell(&body.to_cell()?)?;
    signed_builder.write_bits(&sign, 512)?;
    let signed_serial = signed_builder.build()?;
    assert_eq!(body_signed_cell, signed_serial);
    let parsed_back = WalletV5ExtMsgBody::from_cell(&signed_serial)?;
    assert_eq!(body, parsed_back);
    Ok(())
}

#[test]
fn test_wallet_ext_msg_body_v5_order() -> anyhow::Result<()> {
    let body_signed = TonCell::from_boc_hex(
        "b5ee9c7201020a0100014a0001a17369676e7fffff1168f168d80000010db3172ba8e30d093aa36ec6e9e1f1f874cf38fb4a7914c66a0afcbd562ec6b54537629c135ce86700ae64b87dfc85545b34d561a3f7b429512c8cc02edbedc0c2a001020a0ec3c86d030203020a0ec3c86d03040500644200658250f64e6b787bcaa22ed0e90f9a348a637e5f1e9f2c997923bd441a3dd24911389800000000000000000000000000020a0ec3c86d03060700644200658250f64e6b787bcaa22ed0e90f9a348a637e5f1e9f2c997923bd441a3dd24911389000000000000000000000000000020a0ec3c86d03080900644200658250f64e6b787bcaa22ed0e90f9a348a637e5f1e9f2c997923bd441a3dd24911388800000000000000000000000000000000644200658250f64e6b787bcaa22ed0e90f9a348a637e5f1e9f2c997923bd441a3dd24911388000000000000000000000000000",
    )?;
    let mut parser = body_signed.parser();
    parser.read_bits(body_signed.data_len_bits() - 512)?;
    let sign = parser.read_bits(512)?;

    let body = WalletV5ExtMsgBody::read_signed(&mut body_signed.parser())?.0;
    assert_eq!(body.msgs.len(), 4);

    assert_eq!(Msg::<TonCell>::from_cell(&body.msgs[0])?.info.as_int().unwrap().value.coins.to_u128(), 10000);
    assert_eq!(Msg::<TonCell>::from_cell(&body.msgs[1])?.info.as_int().unwrap().value.coins.to_u128(), 10001);
    assert_eq!(Msg::<TonCell>::from_cell(&body.msgs[2])?.info.as_int().unwrap().value.coins.to_u128(), 10002);
    assert_eq!(Msg::<TonCell>::from_cell(&body.msgs[3])?.info.as_int().unwrap().value.coins.to_u128(), 10003);

    let mut signed_builder = TonCell::builder();
    signed_builder.write_cell(&body.to_cell()?)?;
    signed_builder.write_bits(&sign, 512)?;
    let signed_serial = signed_builder.build()?;
    assert_eq!(body_signed, signed_serial);
    let parsed_back = WalletV5ExtMsgBody::from_cell(&signed_serial)?;
    assert_eq!(body, parsed_back);
    Ok(())
}

#[test]
fn test_signed_internal_request_preserves_send_order_and_modes() -> anyhow::Result<()> {
    // Mainnet wallet transaction 8b8d989a1cb30e3670a7e242a4d0ec4c2ec987bf99310af764296999dbf908ad.
    let cell = TonCell::from_boc_base64(
        "te6cckECCQEAAaIAAaFzaW50f///EWspTWcAAAAzgBH2ubsd0ny2WG9ACJLMcFHgUV1UeQX1trk8rfLNDJvRe0Pl5oZgg/8lrq+GZIkxzDlLZwZbgodG7tavvuC4AuABAgoOw8htAwIDAgoOw8htAwQFAWZiAFgHCHrKuxkXdIHaAhGduaGeslCueGT55UTG8GpmVStkmmJaAAAAAAAAAAAAAAAAAAEIAAABaGIAWAcIesq7GRd0gdoCEZ25oZ6yUK54ZPnlRMbwamZVK2SgC+vCCAAAAAAAAAAAAAAAAAEGAaoPin6lAAAAAAAAAABAYjwvuADmMVGvwJ5uzJMF0XifRZBPGOF0mvPuiNYh5T/UuCqPqwAeuUFbD/ZQG+bu+fHCJzUxAgB2QdUhsvtt84S3xGerPEIDBwA+AAAAAENyb3NzLWNoYWluIHN3YXAgd2l0aGRyYXdhbACkD4p+pRjzT/dzjFADIO9YAPXKCth/soDfN3fPjhE5qYgQA7IOqQ2X22+cJb4jPVnjAB65QVsP9lAb5u758cInNTECAHZB1SGy+23zhLfEZ6s8QJqzOlw=",
    )?;
    let (request, signature) = WalletV5IntMsgBody::read_signed(&mut cell.parser())?;
    assert_eq!(request.wallet_id, WALLET_V5R1_ID_DEFAULT);
    assert_eq!(request.valid_until, 1_797_868_903);
    assert_eq!(request.msg_seqno, 51);
    assert_eq!(request.msgs_modes, [3, 3]);
    assert_eq!(request.msgs.len(), 2);

    for (msg, expected) in request.msgs.iter().zip([25_000_001, 5_000_000]) {
        let message = Msg::<TonCell>::from_cell(msg)?;
        assert_eq!(message.info.as_int().unwrap().value.coins.to_u128(), expected);
    }

    let mut rebuilt = TonCell::builder();
    request.write(&mut rebuilt)?;
    rebuilt.write_bits(signature, 512)?;
    assert_eq!(rebuilt.build()?, cell);
    assert!(WalletV5ExtMsgBody::read_signed(&mut cell.parser()).is_err());
    Ok(())
}

#[test]
fn test_v5_signed_requests_validate_inner_list_and_signature() -> anyhow::Result<()> {
    use crate::block_tlb::{OutAction, OutActionSendMsg, OutActionSetCode, OutList};

    let send = OutAction::SendMsg(OutActionSendMsg {
        mode: 1,
        out_msg: TonCell::empty().clone().into(),
    });

    for prefix in [WalletV5IntMsgBody::PREFIX, WalletV5ExtMsgBody::PREFIX] {
        let body = |list: Option<TonCell>, extended: bool, signature_bits: usize| -> anyhow::Result<TonCell> {
            let mut builder = TonCell::builder();
            builder.write_num(&prefix.value, prefix.bits_len)?;
            builder.write_bits([0; 12], 96)?;
            list.map(TLBRef::new).write(&mut builder)?;
            builder.write_bit(extended)?;
            builder.write_bits([0xa5; 65], signature_bits)?;
            Ok(builder.build()?)
        };
        let parse = |cell: &TonCell| {
            if prefix == WalletV5IntMsgBody::PREFIX {
                WalletV5IntMsgBody::read_signed(&mut cell.parser())
                    .map(|(request, signature)| (request.msgs_modes, signature))
            } else {
                WalletV5ExtMsgBody::read_signed(&mut cell.parser())
                    .map(|(request, signature)| (request.msgs_modes, signature))
            }
        };

        // An absent list still has the extension bit before the signature.
        let empty = body(None, false, 512)?;
        assert_eq!(parse(&empty)?, (vec![], vec![0xa5; 64]));
        assert!(parse(&body(None, true, 512)?).is_err());
        assert!(parse(&body(None, false, 511)?).is_err());
        assert!(parse(&body(None, false, 513)?).is_err());

        let mut extra_ref = TonCell::builder();
        extra_ref.write_cell(&empty)?;
        extra_ref.write_ref(TonCell::empty().clone())?;
        assert!(parse(&extra_ref.build()?).is_err());

        let mut broken = TonCell::builder();
        broken.write_ref(TonCell::empty().clone())?;
        send.write(&mut broken)?;
        broken.write_bit(true)?;
        assert!(parse(&body(Some(broken.build()?), false, 512)?).is_err());

        let mut invalid_end = TonCell::builder();
        invalid_end.write_ref(TonCell::empty().clone())?;
        assert!(parse(&body(Some(invalid_end.build()?), false, 512)?).is_err());

        let set_code = OutAction::SetCode(OutActionSetCode {
            new_code: TonCell::empty().clone().into(),
        });
        let unsupported = OutList::new(vec![set_code]).to_cell()?;
        assert!(parse(&body(Some(unsupported), false, 512)?).is_err());

        let list = OutList::new(vec![send.clone(); 255]).to_cell()?;
        assert!(parse(&body(Some(list.clone()), true, 512)?).is_err());
        assert_eq!(parse(&body(Some(list), false, 512)?)?.0, vec![1; 255]);
        let oversized = OutList::new(vec![send.clone(); 256]).to_cell()?;
        assert!(parse(&body(Some(oversized), false, 512)?).is_err());
    }
    Ok(())
}

#[test]
fn test_v5_internal_body_preserves_distinct_modes() -> anyhow::Result<()> {
    let mut body = WalletV5IntMsgBody {
        wallet_id: WALLET_V5R1_ID_DEFAULT,
        valid_until: u32::MAX,
        msg_seqno: 42,
        msgs_modes: vec![1, 3],
        msgs: vec![1u32.to_cell()?, 2u32.to_cell()?],
    };
    let cell = body.to_cell()?;
    assert_eq!(WalletV5IntMsgBody::from_cell(&cell)?, body);
    assert!(WalletV5ExtMsgBody::from_cell(&cell).is_err());
    assert!(WalletV5IntMsgBody::read_signed(&mut cell.parser()).is_err());

    body.msgs.clear();
    assert!(body.to_cell().is_err());
    Ok(())
}
