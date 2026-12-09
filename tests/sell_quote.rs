//! Wire-shape tests for `GET /tokens/{mint}/sell-quote` (contract `sell-quote.v1`):
//! an ok venue and a refused venue (every amount null, never 0).

use madeonsol::types::*;
use serde_json::json;

#[test]
fn params_serialize_amount_only() {
    let p = SellQuoteParams { amount: "1000000".into() };
    assert_eq!(serde_json::to_value(&p).unwrap(), json!({ "amount": "1000000" }));
}

#[test]
fn ok_and_refused_venues_deserialize() {
    let r: SellQuoteResponse = serde_json::from_value(json!({
        "contract": "sell-quote.v1", "chain": "solana", "mint": "M",
        "status": "ok", "reason": null, "reason_detail": null, "retryable": false,
        "amount_in_raw": "1000000", "token_decimals": 6,
        "price_semantics": "snapshot_not_guaranteed",
        "best_pool_by_quote": { "So11111111111111111111111111111111111111112": "P1" },
        "quotes": [
            { "venue_model": "pumpfun_curve", "pool": "P1", "status": "ok", "reason": null,
              "reason_detail": null, "retryable": false,
              "quote_mint": "So11111111111111111111111111111111111111112", "quote_decimals": 9,
              "amount_out_raw": "18446744073709551615", "gross_out_raw": "18446744073709551615",
              "fees": { "protocol": "100" }, "amount_out_sol_estimate": 1.5,
              "amount_out_usd_estimate": 300.0, "estimate_status": "ok", "age_ms": 120,
              "price_semantics": "snapshot_not_guaranteed",
              "as_of_slot": 100, "head_slot": 101, "slots_behind_head": 1 },
            { "venue_model": "raydium_cpmm", "pool": "P2", "status": "refused", "reason": "state_stale",
              "reason_detail": null, "retryable": true, "quote_mint": null, "quote_decimals": null,
              "amount_out_raw": null, "gross_out_raw": null, "fees": null,
              "amount_out_sol_estimate": null, "amount_out_usd_estimate": null, "estimate_status": null,
              "age_ms": null, "price_semantics": "snapshot_not_guaranteed",
              "as_of_slot": null, "head_slot": null, "slots_behind_head": null }
        ]
    }))
    .unwrap();
    assert_eq!(r.quotes.len(), 2);
    assert_eq!(r.quotes[0].amount_out_raw.as_deref(), Some("18446744073709551615"));
    assert_eq!(r.quotes[0].as_of_slot, Some(100));
    assert!(r.quotes[1].amount_out_raw.is_none());
    assert_eq!(r.quotes[1].reason.as_deref(), Some("state_stale"));
    assert_eq!(r.best_pool_by_quote.len(), 1);
}
