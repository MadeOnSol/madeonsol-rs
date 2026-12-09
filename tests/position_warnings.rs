//! Wire-shape tests for the `position:warnings` WebSocket frames
//! (`position:warning` / `position:status`), including unknown kinds.

use madeonsol::types::*;
use serde_json::json;

#[test]
fn filters_serialize_only_set_lists() {
    let f = PositionWarningsFilters {
        mints: Some(vec!["M".into()]),
        ..Default::default()
    };
    assert_eq!(serde_json::to_value(&f).unwrap(), json!({"mints": ["M"]}));
    let f = PositionWarningsFilters {
        mints: None,
        addresses: Some(vec!["0xabc".into()]),
    };
    assert_eq!(
        serde_json::to_value(&f).unwrap(),
        json!({"addresses": ["0xabc"]})
    );
    assert_eq!(POSITION_WARNINGS_CHANNEL, "position:warnings");
    assert_eq!(POSITION_WARNING_EVENT, "position:warning");
    assert_eq!(POSITION_STATUS_EVENT, "position:status");
}

#[test]
fn bundle_exit_warning_deserializes_and_types_its_detail() {
    let w: PositionWarningEvent = serde_json::from_value(json!({
        "id": "pw1:token:bundle_exit:1", "type": "bundle_exit", "chain": "solana", "token": "M",
        "severity": "high", "observed_at": "2026-12-09T12:00:00Z",
        "source": {"channel": "token:bundles", "event": "token:bundle_exit", "id": "1"},
        "detail": {"cluster_id": 7, "threshold_pct": 90, "sold_fraction": 0.92, "wallet_count": 5}
    }))
    .unwrap();
    assert_eq!(w.r#type, PositionWarningType::BundleExit);
    assert_eq!(w.severity, PositionWarningSeverity::High);
    match w.typed_detail() {
        PositionWarningDetail::BundleExit(d) => {
            assert_eq!(d.cluster_id, Some(7));
            assert_eq!(d.sold_fraction, Some(0.92));
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn kol_sell_and_unlock_detail_follow_the_chain() {
    let rhc: PositionWarningEvent = serde_json::from_value(json!({
        "id": "pw1:rhc:kol_trade:9", "type": "kol_sell", "chain": "robinhood", "token": "0xabc",
        "severity": "medium", "observed_at": null,
        "source": {"channel": "rhc:kol_trades", "event": "rhc:kol_trade", "id": "9"},
        "detail": {"wallet": "0xw", "eth_amount": 0.1, "tx_hash": "0xh", "log_index": 3}
    }))
    .unwrap();
    assert!(rhc.observed_at.is_none());
    assert!(
        matches!(rhc.typed_detail(), PositionWarningDetail::KolSellRhc(d) if d.log_index == Some(3))
    );
    let sol: PositionWarningEvent = serde_json::from_value(json!({
        "id": "pw1:token:unlock_available:2", "type": "unlock_available", "chain": "solana", "token": "M",
        "severity": "medium", "observed_at": "t",
        "source": {"channel": "token:locks", "event": "token:unlock_available", "id": "2"},
        "detail": {"lock_account": "L", "program": "streamflow", "unlock_at": "t", "amount_raw": "18446744073709551615", "locked_amount_raw": null, "decimals": 6}
    }))
    .unwrap();
    match sol.typed_detail() {
        PositionWarningDetail::UnlockSolana(d) => {
            assert_eq!(d.amount_raw.as_deref(), Some("18446744073709551615"))
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn not_yet_emitted_kinds_are_typed() {
    let w: PositionWarningEvent = serde_json::from_value(json!({
        "id": "pw1:dev:sell:3", "type": "dev_sell", "chain": "solana", "token": "M", "severity": "medium",
        "observed_at": "t", "source": {"channel": "dev:activity", "event": "dev:sell", "id": "3"},
        "detail": {"deployer_wallet": "D", "signature": "S", "slot": 1, "token_amount_raw": "1000",
                   "token_decimals": 6, "token_amount": 0.001, "quote_amount": null, "quote_mint": null,
                   "venue": null, "supply_pct": null}
    }))
    .unwrap();
    assert!(
        matches!(w.typed_detail(), PositionWarningDetail::DevSell(d) if d.supply_pct.is_none())
    );
    let w: PositionWarningEvent = serde_json::from_value(json!({
        "id": "pw1:lp:remove:4", "type": "liquidity_removed", "chain": "robinhood", "token": "0xabc",
        "severity": "low", "observed_at": "t", "source": {"channel": "rhc:lp_events", "event": "rhc:lp_event", "id": "4"},
        "detail": {"dex": "uniswap_v3", "pool": "0xp", "provider": null, "share_removed": 0.3,
                   "share_basis": "active_liquidity", "liquidity_delta": "-5", "block_number": 1, "tx_hash": "0xh", "log_index": 0}
    }))
    .unwrap();
    match w.typed_detail() {
        PositionWarningDetail::LiquidityRemoved(d) => {
            assert_eq!(d.share_basis, Some(LiquidityShareBasis::ActiveLiquidity));
            assert!(d.signature.is_none());
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn unknown_kind_severity_and_chain_are_tolerated() {
    let w: PositionWarningEvent = serde_json::from_value(json!({
        "id": "pw1:future:5", "type": "rug_pull_v9", "chain": "base", "token": "T", "severity": "critical",
        "observed_at": null, "source": {"channel": "future:x", "event": "future:y", "id": "5"},
        "detail": {"anything": [1, 2, 3]}
    }))
    .unwrap();
    assert_eq!(w.r#type, PositionWarningType::Other);
    assert_eq!(w.chain, PositionWarningChain::Other);
    assert_eq!(w.severity, PositionWarningSeverity::Other);
    assert_eq!(
        w.typed_detail(),
        PositionWarningDetail::Unknown(json!({"anything": [1, 2, 3]}))
    );
}

#[test]
fn status_frame_deserializes() {
    let s: PositionStatusEvent = serde_json::from_value(json!({
        "version": 1, "watching": {"mints": 1, "addresses": 2}, "cap_per_connection": 25,
        "sources": [
            {"event": "token:bundle_exit", "type": "bundle_exit", "chain": "solana", "source_channel": "token:bundles",
             "delivered": true, "last_source_event_at": null, "replay": "not_in_v1", "durable_history": null},
            {"event": "dev:sell", "type": "dev_sell", "chain": "solana", "source_channel": "dev:activity",
             "delivered": false, "last_source_event_at": "t", "replay": "not_in_v1", "durable_history": "dev_exit_events"},
            {"event": "x:y", "type": "brand_new", "chain": "robinhood", "source_channel": "x",
             "delivered": true, "last_source_event_at": null, "replay": "not_in_v1", "durable_history": null}
        ]
    }))
    .unwrap();
    assert_eq!(s.watching.addresses, 2);
    assert_eq!(s.sources.len(), 3);
    assert!(!s.sources[1].delivered);
    assert_eq!(s.sources[2].r#type, PositionWarningType::Other);
    assert!(s.gap_note.is_none());
}
