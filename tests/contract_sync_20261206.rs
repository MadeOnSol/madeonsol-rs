//! Wire-shape tests for the 2026-12-06 contract sync (#1747): signal inbox,
//! insider flow, data contracts and the unknown-realization counters. Samples
//! mirror the route output, including null / absent cases.

use madeonsol::types::*;
use serde_json::json;

fn de<T: serde::de::DeserializeOwned>(v: serde_json::Value) -> T {
    serde_json::from_value(v).expect("route-shaped sample must deserialize")
}

#[test]
fn signal_inbox_and_ack() {
    let r: SignalInboxResponse = de(json!({
        "products": ["copytrade", "rhc_copytrade"], "scope": "copytrade,rhc_copytrade",
        "signals": [{ "delivery_id": "copytrade:7", "signal_id": 7, "product": "copytrade", "fired_at": "2026-12-06T10:00:00.123456Z",
                      "subscription_id": "s1", "delivery": { "pushed": false, "push_error": null }, "data": { "mint": "M" } }],
        "next_cursor": null, "has_more": false, "acked_cursor": null,
        "retention_days": { "copytrade": 7, "rhc_copytrade": null }, "retained_from": null, "start_before_retention": true
    }));
    assert_eq!(r.signals[0].delivery_id, "copytrade:7");
    assert_eq!(r.signals[0].delivery.as_ref().unwrap().push_error, None);
    assert_eq!(r.retention_days.as_ref().unwrap()["rhc_copytrade"], None);
    let a: SignalInboxAckResponse = de(json!({ "scope": "copytrade", "advanced": false, "acked_now": 0, "acked_cursor": null }));
    assert_eq!(a.advanced, Some(false));
    let q = serde_json::to_value(SignalInboxParams { cursor: Some("acked".into()), ..Default::default() }).unwrap();
    assert_eq!(q, json!({ "cursor": "acked" }));
}

#[test]
fn insider_flow_nulls_are_none() {
    let flow = json!({ "wallets_trading": null, "wallets_selling": null, "buy_trades": null, "sell_trades": null, "buy_sol": null,
        "sell_sol": null, "sell_tokens": null, "unpriced_trades": null, "amounts": null, "net_sell_sol": null, "net_sell_usd": null,
        "net_sell_pct_of_buy_volume": null, "net_sell_pct_of_liquidity": null, "null_reasons": { "net_sell_sol": "not_captured" } });
    let r: TokenInsiderFlowResponse = de(json!({
        "mint": "M", "as_of": "t", "rule_version": "insider_flow_v1", "time_basis": "ingest_clock",
        "windows": { "5m": { "from": "t", "to": "t", "seconds": 300, "status": "not_captured",
            "market": { "buy_trades": null, "sell_trades": null, "buy_sol": null, "sell_sol": null, "unpriced_trades": null },
            "insiders": flow, "by_cohort": { "creator": flow } } },
        "cohorts": { "creator": { "status": "platform_signer", "wallet": null } }, "completeness": { "capture": "not_captured" },
        "liquidity": { "liquidity_usd": null, "updated_at": null, "status": "no_primary_pool" },
        "sol_usd": { "price": null, "source": "x", "status": "unavailable" }
    }));
    let w = &r.windows["5m"];
    assert_eq!(w.insiders.as_ref().unwrap().net_sell_sol, None);
    assert_eq!(w.insiders.as_ref().unwrap().null_reasons.as_ref().unwrap()["net_sell_sol"], "not_captured");
}

#[test]
fn alpha_wallet_route_shape_deserializes() {
    // The route sends { summary, tokens }; the old struct required wallet/positions/bot_signals.
    let r: AlphaWalletResponse = de(json!({
        "summary": { "wallet": "W", "tokens_traded": 3, "wins": 1, "losses": 1, "win_rate": 0.5, "net_pnl_sol": 0.1,
            "total_sol_bought": 1.0, "total_sol_sold": 1.1, "roi": 0.1, "unknown_realizations": 1, "unknown_cost_basis_sol": 0.2,
            "avg_rank": 4.0, "best_rank": 1, "total_buys": 3, "total_sells": 2, "bundle_rate": 0.0, "active_hours": 5,
            "last_seen": "t", "bot_confidence": "low", "bot_signals": ["fixed_buy_size"] },
        "tokens": [{ "token_mint": "M", "rank": 2, "first_buy_sol": null, "first_buy_sol_status": "unknown_consideration",
            "first_buy_at": null, "total_sol_bought": null, "total_sol_sold": 0, "realized_pnl_sol": null,
            "buy_count": 1, "sell_count": 0, "result": "unknown" }]
    }));
    assert_eq!(r.tokens[0].first_buy_sol, None);
    assert_eq!(r.summary.unknown_realizations, Some(1));
    assert!(r.positions.is_empty());
}

#[test]
fn data_contract_and_committed_trades() {
    let r: TokenTradesResponse = de(json!({
        "mint": "M", "trades": [{ "tx_signature": "S", "wallet_address": "W", "action": "buy", "sol_amount": 1.0, "token_amount": 2.0,
            "price_sol": null, "price_usd": null, "market_price_sol": null, "market_price_usd": null, "early_buyer_rank": null, "slot": 1,
            "block_time": 1, "traded_at": "t", "committed_at": "t", "late_by_ms": null, "late": null,
            "market_price_observed_at": null, "market_price_observed_at_status": "not_recorded", "market_price_source": null,
            "market_price_semantics": "last_measured_market_price" }],
        "next_cursor": null, "has_more": false, "filters": { "action": null, "wallet": null, "since": 0, "until": 1 },
        "coverage": { "history_start": 1775984757, "scope": "pump.fun pipeline", "completeness": "not_verified" },
        "committed": { "horizon_at": null, "status": "horizon_unavailable" }, "next_committed_cursor": "cc",
        "data_contract": { "version": "sol-token-trades.v1", "source_as_of": null, "source_cursor": null, "ingest_watermark": null,
            "ingest_watermark_status": "unmeasured" }
    }));
    assert_eq!(r.next_committed_cursor.as_deref(), Some("cc"));
    assert_eq!(r.trades[0].late, None);
    assert_eq!(r.data_contract.unwrap().version.as_deref(), Some("sol-token-trades.v1"));
    let q = serde_json::to_value(TokenTradesParams { order: Some("committed".into()), committed_since: Some(1), ..Default::default() }).unwrap();
    assert_eq!(q, json!({ "order": "committed", "committed_since": 1 }));
}
