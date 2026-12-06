use std::sync::Arc;

use crate::client::HttpCore;
use crate::error::Result;
use crate::types::*;

/// Signal Scorecard endpoints — out-of-sample, machine-readable reliability for
/// each MadeOnSol enrichment signal so bots can weight them programmatically.
#[derive(Debug, Clone)]
pub struct Signals {
    pub(crate) core: Arc<HttpCore>,
}

impl Signals {
    /// v0.16 — Live, out-of-sample backtest for a named signal: per-bucket hit
    /// rate vs base rate, lift, sample size, and test window. Open to any
    /// authenticated tier — it's aggregate, non-sensitive efficacy data.
    ///
    /// Valid `name` values: `dump_cluster_count`, `runner_rate`,
    /// `recycled_early_buyer_count`, `coordination_count`.
    ///
    /// Set [`SignalPerformanceParams::history`] to `Some(true)` to append the
    /// per-day snapshot series for drift inspection.
    pub async fn performance(
        &self,
        name: &str,
        params: &SignalPerformanceParams,
    ) -> Result<SignalPerformance> {
        self.core
            .get(&format!("/signals/{}/performance", name), params)
            .await
    }

    /// v0.16 — Discovery index for the Signal Scorecard: every available signal
    /// with its methodology and the `performance_endpoint` to fetch its live
    /// efficacy. Open to any authenticated tier.
    pub async fn catalog(&self) -> Result<SignalsCatalog> {
        self.core.get("/signals", &()).await
    }

    /// v0.35 — Signal inbox (`GET /signals/inbox`, PRO+): your coordination,
    /// copy-trade, RHC coordination and RHC copy-trade signals in ONE resumable
    /// order, including signals fired while you were offline. Deduplicate on
    /// `delivery_id` (delivery is at least once). Fetching does not acknowledge:
    /// call [`Signals::ack_inbox`]. Set `cursor` to `"acked"` to resume from
    /// your acknowledged position. Answers 503 `feature_disabled` until the
    /// inbox is enabled server-side.
    pub async fn inbox(&self, params: &SignalInboxParams) -> Result<SignalInboxResponse> {
        self.core.get("/signals/inbox", params).await
    }

    /// v0.35 — Acknowledge inbox signals up to and including `cursor`
    /// (`POST /signals/inbox/ack`, PRO+). Monotonic read marker: an older or
    /// equal cursor changes nothing (`advanced: false`); nothing is deleted.
    pub async fn ack_inbox(&self, body: &SignalInboxAckRequest) -> Result<SignalInboxAckResponse> {
        self.core.post_json("/signals/inbox/ack", body).await
    }
}
