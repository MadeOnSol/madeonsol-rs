//! Request and response types for every endpoint in the MadeOnSol API.
//!
//! Field names mirror the JSON wire format exactly so you can paste API examples
//! straight from the docs at <https://madeonsol.com/api-docs>.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ─── Shared enums ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum KolAction {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum LeaderboardPeriod {
    #[serde(rename = "today")]
    Today,
    #[serde(rename = "7d")]
    D7,
    #[serde(rename = "30d")]
    D30,
    #[serde(rename = "90d")]
    D90,
    #[serde(rename = "180d")]
    D180,
}

impl LeaderboardPeriod {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Today => "today",
            Self::D7 => "7d",
            Self::D30 => "30d",
            Self::D90 => "90d",
            Self::D180 => "180d",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum CoordinationPeriod {
    #[serde(rename = "1h")]
    H1,
    #[serde(rename = "6h")]
    H6,
    #[serde(rename = "24h")]
    H24,
    #[serde(rename = "7d")]
    D7,
}

impl CoordinationPeriod {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::H1 => "1h",
            Self::H6 => "6h",
            Self::H24 => "24h",
            Self::D7 => "7d",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum KolStrategy {
    Scalper,
    DayTrader,
    SwingTrader,
    Hodler,
    Mixed,
}

impl KolStrategy {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Scalper => "scalper",
            Self::DayTrader => "day_trader",
            Self::SwingTrader => "swing_trader",
            Self::Hodler => "hodler",
            Self::Mixed => "mixed",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum KolLeaderboardSort {
    Pnl,
    Winrate,
    Volume,
    AvgRoi,
    ProfitFactor,
    EarlyEntryPct,
    Consistency,
}

impl KolLeaderboardSort {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pnl => "pnl",
            Self::Winrate => "winrate",
            Self::Volume => "volume",
            Self::AvgRoi => "avg_roi",
            Self::ProfitFactor => "profit_factor",
            Self::EarlyEntryPct => "early_entry_pct",
            Self::Consistency => "consistency",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DeployerTier {
    Elite,
    Good,
    Moderate,
    Rising,
    Cold,
    #[serde(rename = "unranked")]
    Unranked,
}

impl DeployerTier {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Elite => "elite",
            Self::Good => "good",
            Self::Moderate => "moderate",
            Self::Rising => "rising",
            Self::Cold => "cold",
            Self::Unranked => "unranked",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DeployerSortField {
    BondingRate,
    RecentBondRate,
    TotalBonded,
    LastDeployAt,
}

impl DeployerSortField {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::BondingRate => "bonding_rate",
            Self::RecentBondRate => "recent_bond_rate",
            Self::TotalBonded => "total_bonded",
            Self::LastDeployAt => "last_deploy_at",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum AlertPeriod {
    #[serde(rename = "7d")]
    D7,
    #[serde(rename = "30d")]
    D30,
    #[serde(rename = "all")]
    All,
}

impl AlertPeriod {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::D7 => "7d",
            Self::D30 => "30d",
            Self::All => "all",
        }
    }
}

pub type BestTokensPeriod = AlertPeriod;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum WalletTrackerSummaryPeriod {
    #[serde(rename = "24h")]
    H24,
    #[serde(rename = "7d")]
    D7,
    #[serde(rename = "30d")]
    D30,
}

impl WalletTrackerSummaryPeriod {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::H24 => "24h",
            Self::D7 => "7d",
            Self::D30 => "30d",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum WalletTrackerEventType {
    Swap,
    Transfer,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum WalletTrackerAction {
    Buy,
    Sell,
    TransferIn,
    TransferOut,
}

impl WalletTrackerAction {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Buy => "buy",
            Self::Sell => "sell",
            Self::TransferIn => "transfer_in",
            Self::TransferOut => "transfer_out",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CoordinationDeliveryMode {
    Websocket,
    Webhook,
    Both,
}

impl CoordinationDeliveryMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Websocket => "websocket",
            Self::Webhook => "webhook",
            Self::Both => "both",
        }
    }
}

// ─── KOL ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Default, Serialize)]
pub struct KolFeedParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// LEGACY cursor — return trades strictly older than this ISO 8601
    /// timestamp (skips same-timestamp rows). Prefer `cursor`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    /// PREFERRED pagination: `next_cursor` from the previous page — opaque
    /// strict (traded_at, id) keyset. Cannot be combined with `before`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Poll cursor — only trades strictly newer than this ISO time (feed back `next_since`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// `"token"` embeds the `/token/{mint}` snapshot on each row (≤ 20 distinct mints per page).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<KolAction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kol: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_sol: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_age_max_min: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_sells: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_kol_winrate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strategy: Option<KolStrategy>,
    /// v0.7 — Lower bound on `market_cap_usd_at_trade`. Trades with unknown MC drop out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_mc_usd: Option<f64>,
    /// v0.7 — Upper bound on `market_cap_usd_at_trade`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_mc_usd: Option<f64>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct KolLeaderboardParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<LeaderboardPeriod>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<KolLeaderboardSort>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strategy: Option<KolStrategy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_winrate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Offset into the ranked universe (0–10000); see `KolLeaderboardResponse::universe`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct KolWalletParams {
    /// Comma-separated extras: "pnl_by_token", "recent_winners", "recent_losers".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct KolCoordinationParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<CoordinationPeriod>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_kols: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_avg_winrate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unique_strategies: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_majors: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_minutes: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_score: Option<u32>,
    /// v0.7 — Lower bound on entry MC (MC at first KOL buy).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_mc_usd: Option<f64>,
    /// v0.7 — Upper bound on entry MC.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_mc_usd: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolTradeDeployer {
    pub wallet: String,
    pub tier: String,
    #[serde(default)]
    pub bonding_rate: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolTrade {
    pub tx_signature: String,
    pub wallet_address: String,
    #[serde(default)]
    pub kol_name: Option<String>,
    #[serde(default)]
    pub kol_twitter: Option<String>,
    pub action: KolAction,
    pub token_mint: String,
    #[serde(default)]
    pub token_name: Option<String>,
    #[serde(default)]
    pub token_symbol: Option<String>,
    #[serde(default)]
    pub token_image_url: Option<String>,
    pub sol_amount: f64,
    pub token_amount: f64,
    /// Token market cap in USD at the moment of trade (real-time, sourced
    /// from our in-memory price tracker — not Dexscreener spot, which lags).
    #[serde(default)]
    pub market_cap_usd_at_trade: Option<f64>,
    /// Token price in USD at the moment of trade.
    #[serde(default)]
    pub price_usd_at_trade: Option<f64>,
    pub traded_at: String,
    #[serde(default)]
    pub kol_strategy_tag: Option<String>,
    #[serde(default)]
    pub kol_auto_strategy_tag: Option<String>,
    #[serde(default)]
    pub kol_winrate_7d: Option<f64>,
    #[serde(default)]
    pub kol_winrate_30d: Option<f64>,
    #[serde(default)]
    pub kol_early_entry_pct_30d: Option<f64>,
    #[serde(default)]
    pub kol_is_heating_up: Option<bool>,
    #[serde(default)]
    pub kol_percentile_pnl_7d: Option<f64>,
    #[serde(default)]
    pub kol_percentile_winrate_7d: Option<f64>,
    #[serde(default)]
    pub token_age_minutes: Option<f64>,
    #[serde(default)]
    pub deployer: Option<KolTradeDeployer>,
    #[serde(default)]
    pub deployer_tier: Option<String>,
    /// `include=token` only — the `/token/{mint}` snapshot (`None` past the 20-mint cap).
    #[serde(default)]
    pub token: Option<TokenResponseBody>,
}

/// Free (BASIC) tier 5-minute delay metadata — present only on delayed feed
/// responses (flattened into the feed response types; all `None` on paid keys).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct FreeTierDelayMeta {
    /// e.g. `"5m"`.
    #[serde(default)]
    pub delay: Option<String>,
    #[serde(default)]
    pub delay_seconds: Option<u64>,
    /// The delayed cutoff the page was served at.
    #[serde(default)]
    pub as_of: Option<String>,
    #[serde(default)]
    pub delay_note: Option<String>,
    /// Pricing URL.
    #[serde(default)]
    pub upgrade: Option<String>,
}

/// Present when a filter was applied after the candidate fetch.
/// `scan_truncated: true` means more matches MAY exist past `next_cursor`.
#[derive(Debug, Clone, Deserialize)]
pub struct FeedScanInfo {
    pub post_filtered: bool,
    pub scanned: u64,
    pub scan_truncated: bool,
    pub scan_budget: u64,
}

/// `include_truncated` on the KOL feed — present only when `include=token`
/// hit the 20-distinct-mint cap.
#[derive(Debug, Clone, Deserialize)]
pub struct KolFeedIncludeTruncated {
    #[serde(default)]
    pub token: Vec<String>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolFeedResponse {
    pub trades: Vec<KolTrade>,
    pub count: u32,
    #[serde(default)]
    pub data_age_seconds: Option<u64>,
    /// LEGACY strict timestamp cursor (skips same-timestamp siblings) — pass
    /// as `before`. Prefer `next_cursor`.
    #[serde(default)]
    pub next_before: Option<String>,
    /// Pass as `cursor` for the next (older) page; `None` at the end.
    #[serde(default)]
    pub next_cursor: Option<String>,
    /// `false` only when the candidate feed is exhausted — never inferred
    /// from a short filtered page. `None` on older servers.
    #[serde(default)]
    pub has_more: Option<bool>,
    /// Present when a filter was applied after the candidate fetch.
    #[serde(default)]
    pub scan: Option<FeedScanInfo>,
    /// Poll cursor — pass as `since` to fetch only newer rows.
    #[serde(default)]
    pub next_since: Option<String>,
    /// Echo of the `since` parameter.
    #[serde(default)]
    pub since: Option<String>,
    /// WebSocket channel (`kol:trades`) that pushes the same rows.
    #[serde(default)]
    pub stream: Option<StreamPointer>,
    /// Present only when `include=` was honoured (e.g. `["token"]`).
    #[serde(default)]
    pub included: Option<Vec<String>>,
    /// Present only when `include=token` hit the 20-distinct-mint cap.
    #[serde(default)]
    pub include_truncated: Option<KolFeedIncludeTruncated>,
    /// Present only when an unknown `include=` value was sent
    /// (`{ "<value>": { "status": 400, "error": "..." } }`).
    #[serde(default)]
    pub include_errors: Option<HashMap<String, serde_json::Value>>,
    /// Free-tier delay fields (all `None` on paid keys).
    #[serde(flatten)]
    pub delay: FreeTierDelayMeta,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
    #[serde(default)]
    pub data_contract: Option<DataContract>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolLeaderboardEntry {
    #[serde(default)]
    pub name: Option<String>,
    pub wallet: String,
    #[serde(default)]
    pub strategy_tag: Option<String>,
    #[serde(default)]
    pub auto_strategy_tag: Option<String>,
    pub pnl: f64,
    pub buy_count: u64,
    pub sell_count: u64,
    pub volume: f64,
    #[serde(default)]
    pub win_rate: Option<f64>,
    #[serde(default)]
    pub avg_roi: Option<f64>,
    #[serde(default)]
    pub profit_factor: Option<f64>,
    #[serde(default)]
    pub early_entry_pct_30d: Option<f64>,
    #[serde(default)]
    pub consistency_7d: Option<f64>,
    #[serde(default)]
    pub is_heating_up: Option<bool>,
    #[serde(default)]
    pub is_cold: Option<bool>,
    #[serde(default)]
    pub percentile_pnl_7d: Option<f64>,
    #[serde(default)]
    pub percentile_winrate_7d: Option<f64>,
    #[serde(default)]
    pub percentile_pnl_30d: Option<f64>,
    #[serde(default)]
    pub percentile_winrate_30d: Option<f64>,
    /// Median position hold time in minutes over the trailing 30 days.
    #[serde(default)]
    pub median_hold_minutes_30d: Option<f64>,
    /// Percentile rank for early-entry rate over the trailing 30 days (0–100).
    #[serde(default)]
    pub percentile_early_entry_30d: Option<f64>,
    /// Number of buys with a known entry MC in the period; `None` when that
    /// read failed (`entry_mc_complete: false`).
    #[serde(default)]
    pub entry_mc_samples: Option<u64>,
    /// Average entry market cap (USD) over the period; `None` when unknown.
    #[serde(default)]
    pub avg_entry_mc_usd: Option<f64>,
    /// `classifier_076` | `fifo_auto_v2` | `in_window_auto_512`.
    #[serde(default)]
    pub strategy_tag_source: Option<String>,
    #[serde(default)]
    pub auto_strategy_tag_source: Option<String>,
    /// `fifo_full_history` | `unavailable`; absent = the in-window win rate.
    #[serde(default)]
    pub win_rate_method: Option<String>,
    /// `available` | `partial` | `insufficient_sample` | `no_known_positions` | `no_closed_positions` | `unavailable` | `not_computed_for_period`.
    #[serde(default)]
    pub win_rate_status: Option<String>,
    /// `7d` | `30d`.
    #[serde(default)]
    pub win_rate_window: Option<String>,
    #[serde(default)]
    pub win_rate_rule_version: Option<String>,
    #[serde(default)]
    pub win_rate_computed_at: Option<String>,
    /// Win-rate denominator for win_rate_window.
    #[serde(default)]
    pub closed_positions_known: Option<u32>,
    #[serde(default)]
    pub unknown_realizations_winrate: Option<u32>,
    #[serde(default)]
    pub unknown_realizations: Option<u32>,
    #[serde(default)]
    pub unknown_proceeds_sells: Option<u32>,
    #[serde(default)]
    pub incomplete_reasons: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolLeaderboardPagination {
    pub limit: u32,
    pub offset: u32,
    pub returned: u32,
    /// Entries in the filtered universe.
    pub total: u32,
    pub has_more: bool,
}

/// The fixed ranked set pagination walks (top KOLs by realized PnL for the period).
#[derive(Debug, Clone, Deserialize)]
pub struct KolLeaderboardUniverse {
    pub kind: String,
    pub period: String,
    pub max_size: u32,
    pub size: u32,
    pub note: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolLeaderboardResponse {
    pub leaderboard: Vec<KolLeaderboardEntry>,
    #[serde(default)]
    pub pagination: Option<KolLeaderboardPagination>,
    #[serde(default)]
    pub universe: Option<KolLeaderboardUniverse>,
    /// Start of the entry-MC aggregation window (ISO).
    #[serde(default)]
    pub entry_mc_window_start: Option<String>,
    /// `false` when the entry-MC read failed (entry MC fields are then `None`).
    #[serde(default)]
    pub entry_mc_complete: Option<bool>,
    pub period: String,
    #[serde(default)]
    pub sort: Option<String>,
    /// Echo — present only when the filter was sent.
    #[serde(default)]
    pub strategy: Option<String>,
    /// Echo — present only when the filter was sent.
    #[serde(default)]
    pub min_winrate: Option<f64>,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolPnlByToken {
    pub token_mint: String,
    #[serde(default)]
    pub token_name: Option<String>,
    #[serde(default)]
    pub token_symbol: Option<String>,
    pub buy_count: u32,
    pub sell_count: u32,
    /// SOL bought.
    #[serde(default)]
    pub total_bought: Option<f64>,
    /// SOL sold.
    #[serde(default)]
    pub total_sold: Option<f64>,
    #[serde(default)]
    pub pnl: Option<f64>,
    /// "open" | "win" | "loss".
    #[serde(default)]
    pub result: Option<String>,
    #[serde(default)]
    pub first_trade: Option<String>,
    #[serde(default)]
    pub last_trade: Option<String>,
    #[serde(default)]
    pub unknown_proceeds_sells: Option<u32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolWalletProfile {
    pub kol: KolProfileIdentity,
    pub stats: KolProfileStats,
    #[serde(default)]
    pub scores: Option<HashMap<String, serde_json::Value>>,
    /// Percentile ranks vs the KOL set (null = not ranked).
    #[serde(default)]
    pub peer_ranks: Option<KolPeerRanks>,
    #[serde(default)]
    pub recent_trades: Vec<serde_json::Value>,
    /// Only with `include=pnl_by_token`.
    #[serde(default)]
    pub pnl_by_token: Option<Vec<KolPnlByToken>>,
    #[serde(default)]
    pub recent_winners: Option<Vec<serde_json::Value>>,
    #[serde(default)]
    pub recent_losers: Option<Vec<serde_json::Value>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CoordinationKol {
    pub name: String,
    pub wallet: String,
    #[serde(default)]
    pub buy_sol: Option<f64>,
    #[serde(default)]
    pub sell_sol: Option<f64>,
    #[serde(default)]
    pub exited: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CoordinatedToken {
    pub token_mint: String,
    pub token_name: Option<String>,
    pub token_symbol: Option<String>,
    pub kol_count: u32,
    pub total_buys: u64,
    pub total_sells: u64,
    pub net_sol_flow: f64,
    pub signal: String,
    pub avg_winrate_7d: Option<f64>,
    pub entry_rank_avg: Option<f64>,
    pub unique_strategies: u32,
    pub strategies: Vec<String>,
    pub first_buy_at: String,
    pub last_buy_at: String,
    pub time_to_consensus_sec: i64,
    #[serde(default)]
    pub peak_window_start: Option<String>,
    #[serde(default)]
    pub peak_window_end: Option<String>,
    #[serde(default)]
    pub peak_kols: Option<u32>,
    #[serde(default)]
    pub peak_buys: Option<u64>,
    #[serde(default)]
    pub exited_count: Option<u32>,
    #[serde(default)]
    pub holders_count: Option<u32>,
    #[serde(default)]
    pub coordination_score: Option<u32>,
    /// v0.6 (2026-05-06) — market cap (USD) stamped on the cluster's chronologically-first KOL buy.
    #[serde(default)]
    pub market_cap_usd_at_first_buy: Option<f64>,
    /// v0.6 — current market cap (USD), from `token_prices`.
    #[serde(default)]
    pub market_cap_usd: Option<f64>,
    /// v0.6 — current last-trade price (USD).
    #[serde(default)]
    pub last_price_usd: Option<f64>,
    #[serde(default)]
    pub kols: Option<Vec<CoordinationKol>>,
    /// MC change per window ("5m", "15m", "1h", "2h", "4h"); only windows with enough history.
    #[serde(default)]
    pub mc_change_pct: Option<HashMap<String, Option<f64>>>,
    #[serde(default)]
    pub volume_usd: Option<HashMap<String, f64>>,
    #[serde(default)]
    pub mev_volume_pct: Option<HashMap<String, Option<f64>>>,
    /// Seconds of tracked history behind the windows (capped ~4h05m).
    #[serde(default)]
    pub history_age_seconds: Option<u64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolCoordinationResponse {
    pub coordination: Vec<CoordinatedToken>,
    #[serde(default)]
    pub score_version: Option<String>,
    #[serde(default)]
    pub window_minutes: Option<u32>,
    #[serde(default)]
    pub period: Option<String>,
    #[serde(default)]
    pub min_kols: Option<u32>,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolTokenActivity {
    pub token_mint: String,
    pub summary: KolTokenFlowSummary,
    #[serde(default)]
    pub kols: Vec<KolTokenFlowKol>,
}

// ─── KOL pairs / timing / hot-tokens / pnl / trending ───────────────────────

#[derive(Debug, Clone, Default, Serialize)]
pub struct KolPairsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_shared: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolPairMember {
    pub name: String,
    #[serde(default)]
    pub wallet: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolPair {
    pub kol_a: KolPairMember,
    pub kol_b: KolPairMember,
    pub shared_token_count: u32,
    #[serde(default)]
    pub agreement_rate: Option<f64>,
    #[serde(default)]
    pub shared_tokens: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolPairsResponse {
    pub pairs: Vec<KolPair>,
    pub period: String,
    pub min_shared: u32,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct KolTimingParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolTimingProfile {
    pub tokens_traded: u32,
    pub positions_closed: u32,
    pub avg_hold_minutes: Option<f64>,
    #[serde(default)]
    pub median_hold_minutes: Option<f64>,
    #[serde(default)]
    pub pct_closed_1h: Option<f64>,
    #[serde(default)]
    pub pct_closed_6h: Option<f64>,
    #[serde(default)]
    pub pct_closed_24h: Option<f64>,
    #[serde(default)]
    pub avg_buy_size_sol: Option<f64>,
    #[serde(default)]
    pub avg_sell_size_sol: Option<f64>,
    #[serde(default)]
    pub most_active_hours: Option<Vec<u32>>,
    #[serde(default)]
    pub hour_distribution: Option<HashMap<String, f64>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolTimingResponse {
    pub kol: KolPairMember,
    pub timing: KolTimingProfile,
    pub period: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct KolHotTokensParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_kols: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_avg_winrate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unique_strategies: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HotToken {
    pub token_mint: String,
    pub token_symbol: String,
    pub token_name: String,
    pub kols_total: u32,
    pub kols_recent: u32,
    pub acceleration: f64,
    pub total_buy_sol: f64,
    pub total_sell_sol: f64,
    pub net_flow: f64,
    pub first_kol_buy_age_minutes: Option<f64>,
    #[serde(default)]
    pub kols: Option<Vec<KolPairMember>>,
    #[serde(default)]
    pub token_image_url: Option<String>,
    #[serde(default)]
    pub first_kol_buy_at: Option<String>,
    #[serde(default)]
    pub last_kol_buy_at: Option<String>,
    #[serde(default)]
    pub time_to_consensus_sec: Option<i64>,
    #[serde(default)]
    pub avg_winrate_7d: Option<f64>,
    #[serde(default)]
    pub entry_rank_avg: Option<f64>,
    #[serde(default)]
    pub unique_strategies: Option<u32>,
    #[serde(default)]
    pub strategies: Option<Vec<String>>,
    /// Sells with unknown proceeds, left out of total_sell_sol and net flow. None = not measured.
    #[serde(default)]
    pub unknown_proceeds_sells: Option<u32>,
    /// false when unknown_proceeds_sells > 0. None = not measured.
    #[serde(default)]
    pub sell_sol_complete: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolHotTokensResponse {
    pub hot_tokens: Vec<HotToken>,
    pub period: String,
    pub min_kols: u32,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct KolPnlParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolPnlSummary {
    pub realized_pnl_sol: f64,
    pub total_volume_sol: f64,
    pub tokens_traded: u32,
    pub closed_positions: u32,
    pub open_positions: u32,
    pub win_count: u32,
    pub loss_count: u32,
    pub win_rate: Option<f64>,
    pub profit_factor: Option<f64>,
    pub best_trade_pnl_sol: f64,
    pub worst_trade_pnl_sol: f64,
    pub avg_roi_pct: Option<f64>,
    pub avg_hold_minutes: f64,
    pub median_hold_minutes: f64,
    pub max_drawdown_sol: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolPnlCurvePoint {
    pub date: String,
    pub day_pnl: f64,
    pub cumulative_pnl: f64,
    pub trades: u32,
    /// Sells with unknown proceeds on this day.
    #[serde(default)]
    pub unknown_sells: Option<u32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolClosedPosition {
    pub token_mint: String,
    pub token_symbol: String,
    pub token_name: String,
    pub buy_count: u32,
    pub sell_count: u32,
    pub bought_sol: f64,
    pub sold_sol: f64,
    pub pnl_sol: f64,
    pub roi_pct: f64,
    pub hold_minutes: f64,
    pub result: String,
    pub first_trade: String,
    pub last_trade: String,
    /// Still holds part of the position after the sells.
    #[serde(default)]
    pub still_holding: Option<bool>,
    #[serde(default)]
    pub held_value_sol: Option<f64>,
    #[serde(default)]
    pub unrealized_pnl_sol: Option<f64>,
    /// `known` | `unknown`.
    #[serde(default)]
    pub realization_status: Option<String>,
    #[serde(default)]
    pub unknown_proceeds_sells: Option<u32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolOpenPosition {
    pub token_mint: String,
    pub token_symbol: String,
    pub token_name: String,
    pub buy_count: u32,
    pub bought_sol: f64,
    pub first_buy_at: String,
    #[serde(default)]
    pub held_value_sol: Option<f64>,
    #[serde(default)]
    pub unrealized_pnl_sol: Option<f64>,
    /// false = no live price, so `held_value_sol` / `unrealized_pnl_sol` are 0, not measured.
    #[serde(default)]
    pub is_priced: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolPnlIdentity {
    pub name: String,
    #[serde(default)]
    pub wallet: Option<String>,
    #[serde(default)]
    pub twitter_url: Option<String>,
    #[serde(default)]
    pub strategy_tag: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolPnlResponse {
    pub kol: KolPnlIdentity,
    pub summary: KolPnlSummary,
    #[serde(default)]
    pub pnl_curve: Option<Vec<KolPnlCurvePoint>>,
    #[serde(default)]
    pub closed_positions: Option<Vec<KolClosedPosition>>,
    #[serde(default)]
    pub open_positions: Option<Vec<KolOpenPosition>>,
    pub period: String,
    /// Sells with unknown proceeds in the window. 0 when complete.
    #[serde(default)]
    pub unknown_proceeds_sells: Option<u32>,
    /// Positions excluded from realized PnL / win rate / ROI. 0 when complete.
    #[serde(default)]
    pub unknown_realizations: Option<u32>,
    #[serde(default)]
    pub incomplete_reasons: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct KolTrendingParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_kols: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TrendingToken {
    pub token_mint: String,
    pub token_symbol: String,
    pub token_name: String,
    pub buy_volume_sol: f64,
    pub sell_volume_sol: f64,
    pub net_flow_sol: f64,
    pub buy_count: u32,
    pub sell_count: u32,
    pub kol_count: u32,
    pub latest_buy_age_minutes: Option<f64>,
    #[serde(default)]
    pub token_image_url: Option<String>,
    #[serde(default)]
    pub first_buy_at: Option<String>,
    #[serde(default)]
    pub latest_buy_at: Option<String>,
    #[serde(default)]
    pub kols: Option<Vec<KolPairMember>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolTrendingResponse {
    pub trending: Vec<TrendingToken>,
    pub period: String,
    pub min_kols: u32,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

// ─── KOL entry-order / compare / alerts ─────────────────────────────────────

#[derive(Debug, Clone, Default, Serialize)]
pub struct KolEntryOrderParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolEntryOrderEntry {
    pub rank: u32,
    pub kol_name: Option<String>,
    pub kol_twitter: Option<String>,
    pub wallet: String,
    pub strategy_tag: Option<String>,
    pub auto_strategy_tag: Option<String>,
    pub winrate_7d: Option<f64>,
    pub winrate_30d: Option<f64>,
    pub early_entry_pct_30d: Option<f64>,
    #[serde(default)]
    pub percentile_pnl_7d: Option<f64>,
    #[serde(default)]
    pub percentile_winrate_7d: Option<f64>,
    pub first_buy_at: String,
    pub seconds_after_first: f64,
    pub sol_amount: f64,
    pub token_amount: f64,
    #[serde(default)]
    pub tx_signature: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolEntryOrderResponse {
    pub token_mint: String,
    pub token_name: Option<String>,
    pub token_symbol: Option<String>,
    pub total_kol_buyers: u32,
    pub first_buy_at: String,
    pub last_buy_at: String,
    pub span_sec: i64,
    pub entries: Vec<KolEntryOrderEntry>,
}

#[derive(Debug, Clone)]
pub struct KolCompareParams {
    /// 2–5 Solana wallet addresses. Tier limit: BASIC=2, PRO=4, ULTRA=5.
    pub wallets: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolCompareProfile {
    pub wallet: String,
    pub found: bool,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub twitter_url: Option<String>,
    #[serde(default)]
    pub strategy_tag: Option<String>,
    #[serde(default)]
    pub auto_strategy_tag: Option<String>,
    #[serde(default)]
    pub winrate_7d: Option<f64>,
    #[serde(default)]
    pub winrate_30d: Option<f64>,
    #[serde(default)]
    pub avg_roi_7d: Option<f64>,
    #[serde(default)]
    pub avg_roi_30d: Option<f64>,
    #[serde(default)]
    pub profit_factor_7d: Option<f64>,
    #[serde(default)]
    pub profit_factor_30d: Option<f64>,
    #[serde(default)]
    pub pnl_7d: Option<f64>,
    #[serde(default)]
    pub pnl_30d: Option<f64>,
    #[serde(default)]
    pub early_entry_pct_30d: Option<f64>,
    #[serde(default)]
    pub consistency_7d: Option<f64>,
    #[serde(default)]
    pub median_hold_minutes_30d: Option<f64>,
    #[serde(default)]
    pub closed_positions_7d: Option<u32>,
    #[serde(default)]
    pub closed_positions_30d: Option<u32>,
    #[serde(default)]
    pub is_heating_up: Option<bool>,
    #[serde(default)]
    pub is_cold: Option<bool>,
    #[serde(default)]
    pub percentile_pnl_7d: Option<f64>,
    #[serde(default)]
    pub percentile_winrate_7d: Option<f64>,
    #[serde(default)]
    pub percentile_pnl_30d: Option<f64>,
    #[serde(default)]
    pub percentile_winrate_30d: Option<f64>,
    #[serde(default)]
    pub percentile_early_entry_30d: Option<f64>,
    /// `classifier_076` | `fifo_auto_v2` | `in_window_auto_512`.
    #[serde(default)]
    pub strategy_tag_source: Option<String>,
    /// `fifo_auto_v2` | `in_window_auto_512`.
    #[serde(default)]
    pub auto_strategy_tag_source: Option<String>,
    /// `fifo_full_history` | `unavailable`; absent = the in-window method.
    #[serde(default)]
    pub winrate_method: Option<String>,
    #[serde(default)]
    pub winrate_rule_version: Option<String>,
    #[serde(default)]
    pub winrate_definition: Option<String>,
    #[serde(default)]
    pub winrate_computed_at: Option<String>,
    /// Minimum known closed positions before a win rate is published.
    #[serde(default)]
    pub winrate_min_known: Option<u32>,
    /// Status of winrate_30d: `available` | `partial` | `insufficient_sample` | `no_known_positions` | `no_closed_positions` | `unavailable`.
    #[serde(default)]
    pub winrate_status: Option<String>,
    #[serde(default)]
    pub winrate_status_7d: Option<String>,
    #[serde(default)]
    pub winrate_status_30d: Option<String>,
    /// Win-rate denominator: lots whose realization is proven.
    #[serde(default)]
    pub closed_positions_known_7d: Option<u32>,
    #[serde(default)]
    pub closed_positions_known_30d: Option<u32>,
    /// Known + unknown realizations.
    #[serde(default)]
    pub closed_positions_all_7d: Option<u32>,
    #[serde(default)]
    pub closed_positions_all_30d: Option<u32>,
    /// Unproven realizations: never a win or loss, not in the denominator.
    #[serde(default)]
    pub unknown_realizations_7d: Option<u32>,
    #[serde(default)]
    pub unknown_realizations_30d: Option<u32>,
    #[serde(default)]
    pub unknown_by_reason_30d: Option<HashMap<String, u32>>,
    /// Positions excluded from pnl_7d for unknown proceeds.
    #[serde(default)]
    pub pnl_unknown_realizations_7d: Option<u32>,
    /// Positions with a sell of unknown proceeds, excluded from PnL / win rate / ROI.
    #[serde(default)]
    pub unknown_realizations: Option<u32>,
    #[serde(default)]
    pub unknown_proceeds_sells: Option<u32>,
    /// Empty when complete.
    #[serde(default)]
    pub incomplete_reasons: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolCompareOverlapToken {
    pub token_mint: String,
    pub token_symbol: Option<String>,
    pub token_name: Option<String>,
    pub wallets: Vec<String>,
    pub buy_count: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolCompareResponse {
    pub profiles: Vec<KolCompareProfile>,
    #[serde(default)]
    pub overlap: Option<Vec<KolCompareOverlapToken>>,
    /// What `overlap` covers (top 25 of `total` qualifying tokens, 30 d).
    #[serde(default)]
    pub overlap_meta: Option<KolOverlapMeta>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct KolAlertsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub types: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolAlert {
    #[serde(rename = "type")]
    pub alert_type: String,
    pub severity: String,
    pub detected_at: Option<String>,
    #[serde(flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolAlertsResponse {
    pub alerts: Vec<KolAlert>,
    pub count: u32,
    pub window: String,
    pub types: Vec<String>,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

// ─── Scout leaderboard (v1.9) ───────────────────────────────────────────────

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ScoutLeaderboardSort {
    Swarm3PlusPct,
    NFirstTouches30d,
    Swarm5PlusPct,
    ScoutScore,
}

impl ScoutLeaderboardSort {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Swarm3PlusPct => "swarm_3plus_pct",
            Self::NFirstTouches30d => "n_first_touches_30d",
            Self::Swarm5PlusPct => "swarm_5plus_pct",
            Self::ScoutScore => "scout_score",
        }
    }
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ScoutLeaderboardParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scout_tier: Option<ScoutTier>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ScoutLeaderboardSort>,
}

// ─── Coordination history (v1.9) ────────────────────────────────────────────

#[derive(Debug, Clone, Default, Serialize)]
pub struct CoordinationHistoryParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_score: Option<u32>,
}

// ─── KOL consensus (v1.9) ──────────────────────────────────────────────────

/// `GET /tokens/{mint}/kol-consensus`.
///
/// FIX (2026-10-03 parity): the figures are nested under `consensus` — that
/// is what the route has always returned. Earlier versions of this type
/// declared them at the top level with required `total_kol_buyers`, so every
/// answer with KOL trades failed to deserialize. With no KOL trades:
/// `consensus: None`, `total_kol_buyers: Some(0)`, `complete: Some(true)`.
#[derive(Debug, Clone, Deserialize)]
pub struct KolConsensusResponse {
    pub mint: String,
    #[serde(default)]
    pub current_mc_usd: Option<f64>,
    #[serde(default)]
    pub current_price_usd: Option<f64>,
    #[serde(default)]
    pub consensus: Option<KolConsensus>,
    /// Only on the no-trades answer (then 0).
    #[serde(default)]
    pub total_kol_buyers: Option<u32>,
    #[serde(default)]
    pub total_kol_sellers: Option<u32>,
    #[serde(default)]
    pub complete: Option<bool>,
}

/// The `consensus` block of [`KolConsensusResponse`].
#[derive(Debug, Clone, Deserialize)]
pub struct KolConsensus {
    pub total_kol_buyers: u32,
    pub total_kol_sellers: u32,
    /// Share of KOL buyers with >= 1 recorded sell (any size) — NOT a full exit.
    #[serde(default)]
    pub kol_exit_rate: Option<f64>,
    /// Accurately named copy of `kol_exit_rate`.
    #[serde(default)]
    pub kol_any_sell_rate: Option<f64>,
    #[serde(default)]
    pub kol_exit_rate_definition: Option<String>,
    /// `Some(false)` when the trade read hit its row ceiling.
    #[serde(default)]
    pub complete: Option<bool>,
    #[serde(default)]
    pub truncated: Option<bool>,
    #[serde(default)]
    pub rows_scanned: Option<u64>,
    #[serde(default)]
    pub total_trades: Option<u64>,
    pub net_flow_sol: f64,
    pub total_buy_sol: f64,
    pub total_sell_sol: f64,
    #[serde(default)]
    pub first_kol_buy_at: Option<String>,
    #[serde(default)]
    pub last_kol_buy_at: Option<String>,
    #[serde(default)]
    pub first_touch_wallet: Option<String>,
    #[serde(default)]
    pub first_touch_at: Option<String>,
    #[serde(default)]
    pub median_entry_mc_usd: Option<f64>,
    /// ULTRA only — individual buyer wallet addresses.
    #[serde(default)]
    pub buyers: Option<Vec<String>>,
    /// ULTRA only — wallets that have fully exited.
    #[serde(default)]
    pub exited: Option<Vec<String>>,
}

// ─── Peak history (v1.9) ───────────────────────────────────────────────────

/// `GET /tokens/{mint}/peak-history`.
///
/// FIX (2026-10-03 parity): the figures are nested under `peak_history`
/// (`None` with `found: false` for an unknown mint). Earlier versions of this
/// type declared them at the top level, where every field read `None`.
#[derive(Debug, Clone, Deserialize)]
pub struct PeakHistoryResponse {
    pub mint: String,
    pub found: bool,
    #[serde(default)]
    pub token: Option<PeakHistoryToken>,
    #[serde(default)]
    pub peak_history: Option<PeakHistory>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PeakHistoryToken {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub symbol: Option<String>,
    #[serde(default)]
    pub image_url: Option<String>,
}

/// The `peak_history` block of [`PeakHistoryResponse`].
#[derive(Debug, Clone, Deserialize)]
pub struct PeakHistory {
    #[serde(default)]
    pub peak_mc_usd: Option<f64>,
    #[serde(default)]
    pub peak_mc_updated_at: Option<String>,
    #[serde(default)]
    pub current_mc_usd: Option<f64>,
    #[serde(default)]
    pub current_price_usd: Option<f64>,
    #[serde(default)]
    pub decline_from_peak_pct: Option<f64>,
    #[serde(default)]
    pub mc_at_bond: Option<f64>,
    #[serde(default)]
    pub mc_1h_after_bond: Option<f64>,
    #[serde(default)]
    pub mc_6h_after_bond: Option<f64>,
    #[serde(default)]
    pub mc_24h_after_bond: Option<f64>,
    #[serde(default)]
    pub mc_7d_after_bond: Option<f64>,
    #[serde(default)]
    pub still_alive_1h: Option<bool>,
    #[serde(default)]
    pub time_to_bond_minutes: Option<f64>,
    #[serde(default)]
    pub deployed_at: Option<String>,
    #[serde(default)]
    pub bonded_at: Option<String>,
    #[serde(default)]
    pub mc_tracking_complete: Option<bool>,
}

// ─── Coordination alerts (v1.1) ─────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
pub struct CoordinationAlertRule {
    pub id: String,
    pub name: Option<String>,
    pub min_kols: u32,
    pub window_minutes: u32,
    pub min_score: u32,
    pub include_majors: bool,
    pub cooldown_min: u32,
    pub score_jump_break: u32,
    pub delivery_mode: CoordinationDeliveryMode,
    pub webhook_url: Option<String>,
    /// v0.7 — entry-MC band on the rule (None = open-ended).
    #[serde(default)]
    pub min_mc_usd: Option<f64>,
    #[serde(default)]
    pub max_mc_usd: Option<f64>,
    pub is_active: bool,
    pub created_at: String,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct CoordinationAlertCreateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_kols: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_minutes: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_score: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_majors: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cooldown_min: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score_jump_break: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_mode: Option<CoordinationDeliveryMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
    /// v0.7 — entry-MC band the rule will require for triggers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_mc_usd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_mc_usd: Option<f64>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct CoordinationAlertUpdateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_kols: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_minutes: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_score: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_majors: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cooldown_min: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score_jump_break: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_mode: Option<CoordinationDeliveryMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
    /// v0.7 — pass `Some(0.0)` etc. to update the band; `None` leaves unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_mc_usd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_mc_usd: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CoordinationAlertListResponse {
    pub rules: Vec<CoordinationAlertRule>,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CoordinationAlertCreateResponse {
    pub rule: CoordinationAlertRule,
    /// One-time HMAC secret. Save it — will not be shown again.
    pub webhook_secret: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CoordinationAlertGetResponse {
    pub rule: CoordinationAlertRule,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CoordinationAlertUpdateResponse {
    pub rule: CoordinationAlertRule,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CoordinationAlertDeleteResponse {
    pub deleted: bool,
}

// ─── First-touch signal ────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
pub enum ScoutTier {
    #[serde(rename = "S")] S,
    #[serde(rename = "A")] A,
    #[serde(rename = "B")] B,
    #[serde(rename = "C")] C,
}

impl ScoutTier {
    pub fn as_str(&self) -> &'static str {
        match self {
            ScoutTier::S => "S",
            ScoutTier::A => "A",
            ScoutTier::B => "B",
            ScoutTier::C => "C",
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FirstTouchPreset {
    Scout,
    FreshLaunch,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct FirstTouchesParams {
    /// ISO datetime — events strictly newer than this. Polling cursor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// ISO datetime — events strictly older than this. LEGACY pagination
    /// (skips same-timestamp rows); prefer `cursor`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    /// PREFERRED pagination: `next_cursor` from the previous page — opaque
    /// strict keyset. Cannot be combined with `before`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// 1–100. Default: 50 (BASIC capped at 20).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Single KOL wallet (32–44 base58 chars).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kol: Option<String>,
    /// 0–100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_kol_winrate_7d: Option<f64>,
    /// Restrict to scouts of this tier or better. Requires `n_first_touches_30d >= 30`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_scout_tier: Option<ScoutTier>,
    /// Lower the minimum sample size for scout scoring (default 30).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_n_touches: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strategy: Option<KolStrategy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_age_max_min: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_first_buy_sol: Option<f64>,
    /// Suffix-filter the token mint (e.g. "pump", "bonk").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mint_suffix: Option<String>,
    /// Shortcut filter sets — `scout` = min_scout_tier=B + min_n_touches=30 + token_age_max_min=60.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preset: Option<FirstTouchPreset>,
    /// Comma-separated includes — currently `followers_4h`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include: Option<String>,
    /// v0.7 — Lower bound on `market_cap_usd_at_first_buy`. Touches with unknown MC drop out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_mc_usd: Option<f64>,
    /// v0.7 — Upper bound on `market_cap_usd_at_first_buy`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_mc_usd: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FirstTouchKol {
    /// Wallet address — only present on Ultra tier.
    #[serde(default)]
    pub wallet: Option<String>,
    pub name: Option<String>,
    pub twitter_url: Option<String>,
    pub winrate_7d: Option<f64>,
    pub strategy: Option<String>,
    pub scout_tier: Option<ScoutTier>,
    /// Same as swarm_3plus_pct on the scout leaderboard.
    pub scout_score: Option<f64>,
    pub n_first_touches_30d: Option<u32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FirstTouchEvent {
    pub token_mint: String,
    pub token_symbol: Option<String>,
    pub token_name: Option<String>,
    pub token_image_url: Option<String>,
    pub first_buy_at: String,
    pub sol_amount: Option<f64>,
    pub token_amount: Option<f64>,
    pub tx_signature: Option<String>,
    pub token_age_minutes: Option<u32>,
    pub first_kol: FirstTouchKol,
    #[serde(default)]
    pub followers_4h: Option<u32>,
    /// v0.6 (2026-05-06) — market cap (USD) stamped on the exact tx that fired
    /// the first KOL buy, joined via `tx_signature`.
    #[serde(default)]
    pub market_cap_usd_at_first_buy: Option<f64>,
    /// v0.6 — token price (USD) at the same moment.
    #[serde(default)]
    pub price_usd_at_first_buy: Option<f64>,
    /// v0.6 — current market cap (USD), from `token_prices`.
    #[serde(default)]
    pub market_cap_usd: Option<f64>,
    /// v0.6 — current last-trade price (USD).
    #[serde(default)]
    pub last_price_usd: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FirstTouchesResponse {
    pub events: Vec<FirstTouchEvent>,
    pub count: u32,
    /// LEGACY strict timestamp cursor — prefer `next_cursor`.
    #[serde(default)]
    pub next_before: Option<String>,
    /// Pass as `cursor` for the next (older) page; `None` at the end.
    #[serde(default)]
    pub next_cursor: Option<String>,
    /// `false` only when the candidate feed is exhausted. `None` on older servers.
    #[serde(default)]
    pub has_more: Option<bool>,
    /// Present when a filter was applied after the candidate fetch.
    #[serde(default)]
    pub scan: Option<FeedScanInfo>,
    /// Poll cursor — pass as `since` for only-newer rows.
    #[serde(default)]
    pub next_since: Option<String>,
    /// Echo of the `since` parameter.
    #[serde(default)]
    pub since: Option<String>,
    #[serde(default)]
    pub data_age_seconds: Option<u32>,
    /// WebSocket channel (`kol:first_touches`) that pushes the same rows.
    #[serde(default)]
    pub stream: Option<StreamPointer>,
    /// Free-tier delay fields (all `None` on paid keys).
    #[serde(flatten)]
    pub delay: FreeTierDelayMeta,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FirstTouchSubscriptionFilters {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kol: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mint_suffix: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_first_buy_sol: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_scout_tier: Option<ScoutTier>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_n_touches: Option<u32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FirstTouchSubscription {
    pub id: String,
    pub name: Option<String>,
    pub filters: FirstTouchSubscriptionFilters,
    pub delivery_mode: CoordinationDeliveryMode,
    pub webhook_url: Option<String>,
    /// v0.7 — first-touch MC band on the subscription (None = open-ended).
    #[serde(default)]
    pub min_mc_usd: Option<f64>,
    #[serde(default)]
    pub max_mc_usd: Option<f64>,
    pub is_active: bool,
    pub created_at: String,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct FirstTouchSubscriptionCreateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<FirstTouchSubscriptionFilters>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_mode: Option<CoordinationDeliveryMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
    /// v0.7 — first-touch MC band on the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_mc_usd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_mc_usd: Option<f64>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct FirstTouchSubscriptionUpdateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<FirstTouchSubscriptionFilters>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_mode: Option<CoordinationDeliveryMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
    /// v0.7 — pass `Some(0.0)` etc. to update the band; `None` leaves unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_mc_usd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_mc_usd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FirstTouchSubscriptionListResponse {
    pub subscriptions: Vec<FirstTouchSubscription>,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FirstTouchSubscriptionCreateResponse {
    pub subscription: FirstTouchSubscription,
    /// One-time HMAC secret. Save it — will not be shown again.
    pub webhook_secret: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FirstTouchSubscriptionGetResponse {
    pub subscription: FirstTouchSubscription,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FirstTouchSubscriptionUpdateResponse {
    pub subscription: FirstTouchSubscription,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FirstTouchSubscriptionDeleteResponse {
    pub ok: bool,
}

// ─── Deployer Hunter ────────────────────────────────────────────────────────

#[derive(Debug, Clone, Default, Serialize)]
pub struct DeployerLeaderboardParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier: Option<DeployerTier>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<DeployerSortField>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct DeployerTokensParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
    /// `true` = only tokens that graduated; `total` / `has_more` then count the bonded set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only_bonded: Option<bool>,
    /// v0.34 — opt in (TR-03) to `launches_24h` on the response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_launches_24h: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct DeployerAlertsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// LEGACY cursor — return alerts strictly older than this ISO 8601
    /// timestamp (skips same-timestamp siblings). Prefer `cursor`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    /// PREFERRED pagination: `next_cursor` from the previous page — opaque
    /// strict (created_at, id) keyset. Not combinable with `before` / `offset`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Only alerts for this token mint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_mint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
    /// PRO/ULTRA only. BASIC subscribers receive HTTP 403.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier: Option<DeployerTier>,
    /// Filter by alert_type (e.g. "new_deploy", "bonded").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alert_type: Option<String>,
    /// Filter by alert priority ("high" | "medium" | "low").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<String>,
    /// Only alerts where at least N KOLs bought the token.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_kol_buys: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct DeployerAlertStatsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<AlertPeriod>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct BestTokensParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<BestTokensPeriod>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct RecentBondsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// ISO 8601 datetime — only bonds strictly newer than this timestamp.
    /// Pass `next_since` from the previous response for incremental polling.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// Filter by deployer reputation tier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier: Option<DeployerTier>,
    /// Only bonds that reached at least this peak market cap (USD).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peak_mc_min: Option<u64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerTierCounts {
    pub elite: u32,
    pub good: u32,
    pub rising: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerStats {
    pub tracked_count: u32,
    pub signals_today: u32,
    pub bonds_detected: u32,
    pub bond_rate: f64,
    pub tiers: DeployerTierCounts,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
    /// Mean MC (USD) at alert per tier over 30 d; tier value null = unknown.
    #[serde(default)]
    pub avg_mc_at_alert_usd_30d: Option<HashMap<String, Option<f64>>>,
    /// Alerts with an MC sample per tier over 30 d; null when the aggregate failed.
    #[serde(default)]
    pub mc_at_alert_samples_30d: Option<HashMap<String, Option<u64>>>,
    #[serde(default)]
    pub mc_at_alert_window_start: Option<String>,
    /// false = the MC aggregate read failed; the two maps above are then null.
    #[serde(default)]
    pub mc_at_alert_complete: Option<bool>,
}

// ─── Shared: DeployerSummary (used by RecentBond, DeployerAlert) ─────────────

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerSummary {
    pub wallet_address: String,
    pub tier: DeployerTier,
    #[serde(default)]
    pub bonding_rate: Option<f64>,
    #[serde(default)]
    pub total_bonded: Option<u32>,
    #[serde(default)]
    pub recent_outcomes: Option<String>,
    #[serde(default)]
    pub recent_bond_rate: Option<f64>,
    #[serde(default)]
    pub total_tokens_deployed: Option<u32>,
    /// Peak market cap (USD) of this deployer's best token to date. Populated on alert rows.
    #[serde(default)]
    pub best_token_peak_mc: Option<f64>,
    /// Fraction of the deployer's labeled tokens that ran (peak >=60min after deploy) vs dumped.
    #[serde(default)]
    pub runner_rate: Option<f64>,
    /// Confidence denominator; gate on >=3.
    #[serde(default)]
    pub labeled_tokens: Option<i64>,
    #[serde(default)]
    pub avg_time_to_bond_minutes: Option<i64>,
    /// Populated on alert rows.
    #[serde(default)]
    pub instant_bonds: Option<i64>,
    /// Count of labeled tokens that ran. Populated on alert rows.
    #[serde(default)]
    pub runner_tokens: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerLeaderboardEntry {
    pub id: String,
    pub wallet_address: String,
    pub tier: DeployerTier,
    pub bonding_rate: f64,
    pub recent_bond_rate: f64,
    pub total_tokens_deployed: u32,
    pub total_bonded: u32,
    #[serde(default)]
    pub last_deploy_at: Option<String>,
    #[serde(default)]
    pub recent_outcomes: Option<String>,
    #[serde(default)]
    pub avg_time_to_bond_minutes: Option<f64>,
    /// Fraction of the deployer's labeled tokens that ran (peak >=60min after deploy) vs dumped.
    #[serde(default)]
    pub runner_rate: Option<f64>,
    /// Confidence denominator; gate on >=3.
    #[serde(default)]
    pub labeled_tokens: Option<i64>,
    #[serde(default)]
    pub best_token_peak_mc: Option<f64>,
    #[serde(default)]
    pub avg_peak_mc: Option<f64>,
    #[serde(default)]
    pub last_bond_at: Option<String>,
    #[serde(default)]
    pub is_tracked: Option<bool>,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub first_seen_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerLeaderboardResponse {
    pub deployers: Vec<DeployerLeaderboardEntry>,
    pub total: u32,
    pub limit: u32,
    pub offset: u32,
    pub has_more: bool,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerToken {
    pub id: String,
    pub token_mint: String,
    #[serde(default)]
    pub token_name: Option<String>,
    #[serde(default)]
    pub token_symbol: Option<String>,
    #[serde(default)]
    pub deployed_at: Option<String>,
    #[serde(default)]
    pub bonded_at: Option<String>,
    #[serde(default)]
    pub time_to_bond_minutes: Option<f64>,
    #[serde(default)]
    pub peak_market_cap: Option<f64>,
    #[serde(default)]
    pub mc_at_bond: Option<f64>,
    #[serde(default)]
    pub market_cap_at_alert: Option<f64>,
    #[serde(default)]
    pub alerted_at: Option<String>,
    /// create → migrate within ~90 s (a bundle filled the curve).
    #[serde(default)]
    pub instant_bond: Option<bool>,
}

/// A LaunchLab (bonk) / bags token from our own DB on `GET /deployer-hunter/{wallet}`.
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerLaunchpadToken {
    pub mint: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub symbol: Option<String>,
    /// e.g. `"launchlab"` (bonk) | `"bags"`.
    pub launchpad: String,
    /// Graduated / bonded.
    pub complete: bool,
    pub deployed_at: String,
    #[serde(default)]
    pub bonded_at: Option<String>,
    #[serde(default)]
    pub peak_market_cap: Option<f64>,
}

/// The `deployer` row inside [`DeployerProfileResponse`].
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerProfileRow {
    pub id: String,
    pub wallet_address: String,
    #[serde(default)]
    pub total_tokens_deployed: Option<i64>,
    #[serde(default)]
    pub total_bonded: Option<i64>,
    #[serde(default)]
    pub instant_bonds: Option<i64>,
    #[serde(default)]
    pub bonding_rate: Option<f64>,
    #[serde(default)]
    pub recent_bond_rate: Option<f64>,
    #[serde(default)]
    pub tier: Option<DeployerTier>,
    #[serde(default)]
    pub is_tracked: Option<bool>,
    #[serde(default)]
    pub avg_time_to_bond_minutes: Option<f64>,
    #[serde(default)]
    pub best_token_peak_mc: Option<f64>,
    #[serde(default)]
    pub avg_peak_mc: Option<f64>,
    /// Raw DB column (shape not guaranteed).
    #[serde(default)]
    pub recent_outcomes: Option<serde_json::Value>,
    /// Fraction of labeled tokens that ran (peak ≥ 60 min). Gate on `labeled_tokens` ≥ 3.
    #[serde(default)]
    pub runner_rate: Option<f64>,
    #[serde(default)]
    pub runner_tokens: Option<i64>,
    #[serde(default)]
    pub labeled_tokens: Option<i64>,
    #[serde(default)]
    pub post_bond_survival_rate: Option<f64>,
    #[serde(default)]
    pub post_bond_2x_rate: Option<f64>,
    #[serde(default)]
    pub post_bond_labeled_count: Option<i64>,
    #[serde(default)]
    pub first_seen_at: Option<String>,
    #[serde(default)]
    pub last_deploy_at: Option<String>,
    #[serde(default)]
    pub last_bond_at: Option<String>,
    #[serde(default)]
    pub label: Option<String>,
}

/// `pump_stats` on [`DeployerProfileResponse`] — aggregated from the live
/// pump.fun API (not our DB).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeployerPumpStats {
    pub total: u64,
    pub bonded: u64,
    pub bonding_rate: f64,
    #[serde(default)]
    pub best_ath_mc: Option<f64>,
    #[serde(default)]
    pub avg_ath_mc: Option<f64>,
}

/// `GET /deployer-hunter/{wallet}` — what `client.deployer().profile()` returns.
/// The route has always nested the deployer row under `deployer` (`None` with
/// `is_deployer: false` for an untracked wallet); the earlier flat
/// [`DeployerProfile`] could not deserialize any answer.
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerProfileResponse {
    pub is_deployer: bool,
    /// Only on the `is_deployer: false` answer.
    #[serde(default)]
    pub wallet: Option<String>,
    #[serde(default)]
    pub deployer: Option<DeployerProfileRow>,
    /// `None` when not a deployer.
    #[serde(default)]
    pub pump_stats: Option<DeployerPumpStats>,
    /// Raw pump.fun API token list (pump.fun-launched tokens only).
    #[serde(default)]
    pub pump_tokens: Vec<DeployerPumpToken>,
    /// `true` when the pump.fun API read failed (`pump_tokens` is then empty);
    /// `None` on the not-a-deployer answer.
    #[serde(default)]
    pub pump_error: Option<bool>,
    /// Our own LaunchLab/bonk + bags tokens for this deployer.
    #[serde(default)]
    pub launchpad_tokens: Vec<DeployerLaunchpadToken>,
    /// PRO+ funding evidence; absent below PRO or when the feature is off.
    #[serde(default)]
    pub funding: Option<serde_json::Value>,
    #[serde(default)]
    pub funding_features: Option<serde_json::Value>,
    /// PRO+ capital intelligence; absent when disabled.
    #[serde(default)]
    pub capital_intelligence: Option<serde_json::Value>,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
    #[serde(default)]
    pub data_contract: Option<DataContract>,
}

/// Not what `GET /deployer-hunter/{wallet}` returns — use [`DeployerProfileResponse`].
/// Kept for source compatibility.
#[deprecated(note = "not the wire shape of GET /deployer-hunter/{wallet}; use DeployerProfileResponse")]
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerProfile {
    pub wallet: String,
    pub tier: DeployerTier,
    pub bonding_rate: f64,
    pub recent_bond_rate: f64,
    pub total_deployed: u32,
    pub total_bonded: u32,
    pub last_deploy_at: Option<String>,
    pub first_seen: Option<String>,
    /// Fraction of the deployer's labeled tokens that ran (peak >=60min after deploy) vs dumped.
    #[serde(default)]
    pub runner_rate: Option<f64>,
    /// Confidence denominator; gate on >=3.
    #[serde(default)]
    pub labeled_tokens: Option<i64>,
    #[serde(default)]
    pub avg_time_to_bond_minutes: Option<i64>,
    #[serde(default)]
    pub tokens: Option<Vec<DeployerToken>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerTokensResponse {
    pub tokens: Vec<DeployerToken>,
    #[serde(default)]
    pub total: u64,
    #[serde(default)]
    pub limit: Option<u32>,
    #[serde(default)]
    pub offset: Option<u32>,
    #[serde(default)]
    pub has_more: Option<bool>,
    /// Present on the not-a-deployer empty page.
    #[serde(default)]
    pub wallet: Option<String>,
    /// v0.34 — present only with `include_launches_24h = true`. `count` is
    /// `None` (never 0) unless `status == "observed"`.
    #[serde(default)]
    pub launches_24h: Option<DeployerLaunches24h>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KolBuysSummary {
    pub count: u32,
    pub total_sol: f64,
    pub kols: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerAlert {
    pub id: String,
    pub token_mint: String,
    #[serde(default)]
    pub token_name: Option<String>,
    #[serde(default)]
    pub token_symbol: Option<String>,
    pub alert_type: String,
    pub title: String,
    pub message: String,
    pub priority: String,
    pub created_at: String,
    #[serde(default)]
    pub market_cap_at_alert: Option<f64>,
    /// Deployer wallet's SOL balance at alert time, in SOL. `None` when unknown.
    #[serde(default)]
    pub deployer_sol_balance: Option<f64>,
    /// Launchpad the token was deployed on.
    #[serde(default)]
    pub launchpad: Option<String>,
    pub deployers: DeployerSummary,
    #[serde(default)]
    pub kol_buys: Option<KolBuysSummary>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerAlertsResponse {
    pub alerts: Vec<DeployerAlert>,
    pub limit: u32,
    pub offset: u32,
    /// LEGACY strict timestamp cursor — pass as `before`. Prefer `next_cursor`.
    #[serde(default)]
    pub next_before: Option<String>,
    /// Pass as `cursor` for the next (older) page; `None` at the end.
    #[serde(default)]
    pub next_cursor: Option<String>,
    /// `false` only when the candidate feed is exhausted. `None` on older servers.
    #[serde(default)]
    pub has_more: Option<bool>,
    /// `false` only if `kol_buys` could not be aggregated exactly (counts are
    /// then lower bounds).
    #[serde(default)]
    pub kol_buys_complete: Option<bool>,
    /// Present with `min_kol_buys`.
    #[serde(default)]
    pub scan: Option<FeedScanInfo>,
    #[serde(default)]
    pub data_age_seconds: Option<u64>,
    /// Free-tier delay fields (all `None` on paid keys).
    #[serde(flatten)]
    pub delay: FreeTierDelayMeta,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BondRateStats {
    pub total_deploys: u32,
    pub total_bonded: u32,
    pub rate: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MultiplierStats {
    pub total_with_mc: u32,
    pub pct_2x: f64,
    pub pct_5x: f64,
    pub pct_10x: f64,
    pub pct_50x: f64,
    pub avg_multiplier: f64,
    pub best_multiplier: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TierStats {
    pub deploys: u32,
    pub bonded: u32,
    pub bond_rate: f64,
    #[serde(default)]
    pub avg_multiplier: Option<f64>,
    pub total_with_mc: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerAlertStats {
    pub bond_rate: BondRateStats,
    pub multiplier: MultiplierStats,
    pub tiers: HashMap<String, TierStats>,
    pub period: String,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
    /// Rows the aggregates were computed over.
    #[serde(default)]
    pub sampled_rows: Option<u64>,
    /// true = the safety ceiling was hit; aggregates are a sample, not the population.
    #[serde(default)]
    pub truncated: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BestToken {
    pub id: String,
    pub token_mint: String,
    #[serde(default)]
    pub token_name: Option<String>,
    #[serde(default)]
    pub token_symbol: Option<String>,
    #[serde(default)]
    pub token_image_url: Option<String>,
    pub bonded_at: String,
    #[serde(default)]
    pub peak_market_cap: Option<f64>,
    #[serde(default)]
    pub mc_at_bond: Option<f64>,
    #[serde(default)]
    pub market_cap_at_alert: Option<f64>,
    #[serde(default)]
    pub mc_multiplier: Option<f64>,
    pub deployer_wallet: String,
    pub deployer_tier: DeployerTier,
    #[serde(default)]
    pub alerted_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BestTokensResponse {
    pub tokens: Vec<BestToken>,
    pub period: String,
    pub limit: u32,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RecentBond {
    pub id: String,
    pub token_mint: String,
    #[serde(default)]
    pub token_name: Option<String>,
    #[serde(default)]
    pub token_symbol: Option<String>,
    #[serde(default)]
    pub token_image_url: Option<String>,
    pub deployed_at: String,
    pub bonded_at: String,
    #[serde(default)]
    pub time_to_bond_minutes: Option<f64>,
    #[serde(default)]
    pub peak_market_cap: Option<f64>,
    #[serde(default)]
    pub mc_at_bond: Option<f64>,
    pub deployers: DeployerSummary,
    /// create → migrate within ~90 s (a bundle filled the curve).
    #[serde(default)]
    pub instant_bond: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RecentBondsResponse {
    pub tokens: Vec<RecentBond>,
    pub limit: u32,
    /// Cursor for incremental polling — pass as `since` on the next call to
    /// fetch only newer bonds.
    #[serde(default)]
    pub next_since: Option<String>,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerStreak {
    #[serde(rename = "type")]
    pub streak_type: String,
    pub count: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerRollingRate {
    pub window_end: u32,
    pub bond_rate: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerStretch {
    pub start_index: u32,
    pub end_index: u32,
    pub bond_rate: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerTrajectoryData {
    pub current_streak: DeployerStreak,
    pub longest_bond_streak: u32,
    pub longest_fail_streak: u32,
    pub rolling_bond_rates: Vec<DeployerRollingRate>,
    pub trend: String,
    pub avg_days_between_deploys: Option<f64>,
    pub avg_recovery_tokens: Option<f64>,
    pub best_stretch: Option<DeployerStretch>,
    pub worst_stretch: Option<DeployerStretch>,
    pub total_tokens_analyzed: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerTrajectoryDeployer {
    pub wallet_address: String,
    pub total_tokens_deployed: u32,
    pub total_bonded: u32,
    pub bonding_rate: f64,
    pub recent_bond_rate: f64,
    pub tier: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct DeployerTrajectoryParams {
    /// Pass `"daily_snapshots"` for up to 90 daily tier/bonding snapshots.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerDailySnapshot {
    pub snapshot_date: String,
    pub tier: String,
    pub total_tokens_deployed: u32,
    pub total_bonded: u32,
    pub bonding_rate: f64,
    pub recent_bond_rate: f64,
    #[serde(default)]
    pub avg_peak_mc: Option<f64>,
    #[serde(default)]
    pub best_token_peak_mc: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerTrajectoryResponse {
    pub deployer: DeployerTrajectoryDeployer,
    pub trajectory: DeployerTrajectoryData,
    /// Present when `include=daily_snapshots` is requested.
    #[serde(default)]
    pub daily_snapshots: Option<Vec<DeployerDailySnapshot>>,
}

// ─── Deployer history (/deployer-hunter/{wallet}/history) ────────────────────

/// Query params for [`Deployer::history`](crate::api::deployer::Deployer::history).
/// Unset fields are omitted from the query string.
#[derive(Debug, Clone, Default, Serialize)]
pub struct DeployerHistoryParams {
    /// Number of daily snapshots to return (1..=365). Defaults server-side when unset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// A single daily performance snapshot for a deployer wallet.
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerSnapshot {
    /// Snapshot date (ISO 8601).
    pub date: String,
    pub tier: String,
    pub is_tracked: bool,
    pub total_deployed: i64,
    pub total_bonded: i64,
    /// Lifetime bonding rate. `None` when unavailable.
    #[serde(default)]
    pub bonding_rate: Option<f64>,
    /// Recent (rolling) bond rate. `None` when unavailable.
    #[serde(default)]
    pub recent_bond_rate: Option<f64>,
    /// Average peak market cap across deploys. `None` when unavailable.
    #[serde(default)]
    pub avg_peak_mc: Option<f64>,
    /// Peak market cap of the best token. `None` when unavailable.
    #[serde(default)]
    pub best_token_peak_mc: Option<f64>,
}

/// Daily performance snapshots for a deployer wallet.
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerHistoryResponse {
    pub is_deployer: bool,
    pub wallet: String,
    pub snapshots: Vec<DeployerSnapshot>,
}

// ─── Deployer as-of (/deployer-hunter/{wallet}/as-of) ─────────────────────────

/// Query params for [`Deployer::as_of`](crate::api::deployer::Deployer::as_of).
#[derive(Debug, Clone, Default, Serialize)]
pub struct DeployerAsOfParams {
    /// YYYY-MM-DD (UTC). Unset = today. Must be >= 2026-04-07 and not in the future.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
}

/// The reputation snapshot current on the requested date. `snapshot_date` can be
/// earlier than `requested_date` (snapshots are write-on-change); `carried: true`
/// means the state was recorded earlier and had not changed by then.
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerAsOfSnapshot {
    pub snapshot_date: String,
    pub carried: bool,
    #[serde(default)]
    pub tier: Option<String>,
    #[serde(default)]
    pub is_tracked: Option<bool>,
    #[serde(default)]
    pub total_deployed: Option<i64>,
    #[serde(default)]
    pub total_bonded: Option<i64>,
    #[serde(default)]
    pub bonding_rate: Option<f64>,
    #[serde(default)]
    pub recent_bond_rate: Option<f64>,
    #[serde(default)]
    pub avg_peak_mc: Option<f64>,
    #[serde(default)]
    pub best_token_peak_mc: Option<f64>,
    #[serde(default)]
    pub captured_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerAsOfResponse {
    pub is_deployer: bool,
    pub wallet: String,
    pub requested_date: String,
    /// `true` when a snapshot at or before `requested_date` exists.
    pub as_of: bool,
    /// `None` when no snapshot exists at or before `requested_date` — nothing is
    /// ever synthesized.
    #[serde(default)]
    pub snapshot: Option<DeployerAsOfSnapshot>,
    #[serde(default)]
    pub first_snapshot_date: Option<String>,
    pub note: String,
}

// ─── Deployer creator-fee rewards (/deployer-hunter/{wallet}/rewards) ─────────

/// `sol` / `usdc` are summed separately (never mixed); `usd` is `None` (not 0)
/// when a SOL amount exists and no SOL price was available.
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerRewardsMoney {
    pub sol: f64,
    pub usdc: f64,
    #[serde(default)]
    pub usd: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerRewardsRail {
    pub sol: f64,
    pub usdc: f64,
    #[serde(default)]
    pub usd: Option<f64>,
    pub count: i64,
    #[serde(default)]
    pub first_at: Option<String>,
    #[serde(default)]
    pub last_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerRewardsDirectClaims {
    #[serde(flatten)]
    pub rail: DeployerRewardsRail,
    pub window_days: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerRewardsSharePayouts {
    #[serde(flatten)]
    pub rail: DeployerRewardsRail,
    pub tokens: i64,
    pub on_own_tokens: DeployerRewardsMoney,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerRewardsCollected {
    pub sol: f64,
    pub usdc: f64,
    #[serde(default)]
    pub usd: Option<f64>,
    pub direct_claims: DeployerRewardsDirectClaims,
    pub social_claims: DeployerRewardsRail,
    pub share_payouts: DeployerRewardsSharePayouts,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerRewardsAttributed {
    pub sol: f64,
    pub usdc: f64,
    #[serde(default)]
    pub usd: Option<f64>,
    pub count: i64,
    pub to_self: DeployerRewardsMoney,
    pub to_others: DeployerRewardsMoney,
    /// Share of attributed fees redirected away from the deployer, 0–100. `None` with no attributed fees.
    #[serde(default)]
    pub redirected_pct: Option<f64>,
    pub tokens_with_payouts: i64,
    pub distributions: i64,
    pub recipients: i64,
    #[serde(default)]
    pub first_at: Option<String>,
    #[serde(default)]
    pub last_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerRewardsSocial {
    pub platform: i64,
    pub user_id: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerRewardsTopToken {
    pub mint: String,
    pub quote: String,
    pub total: f64,
    #[serde(default)]
    pub total_usd: Option<f64>,
    pub to_self: f64,
    #[serde(default)]
    pub to_self_usd: Option<f64>,
    pub payouts: i64,
    pub recipients: i64,
    pub last_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerRewardsTopRecipient {
    pub address: String,
    pub quote: String,
    pub total: f64,
    #[serde(default)]
    pub total_usd: Option<f64>,
    pub tokens: i64,
    pub payouts: i64,
    pub last_at: String,
    pub is_self: bool,
    pub is_social_pda: bool,
    #[serde(default)]
    pub social: Option<DeployerRewardsSocial>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerRewardsQuote {
    #[serde(default)]
    pub sol_usd: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerRewardsCoverage {
    pub payouts_since: String,
    pub direct_claims_window_days: i64,
    pub note: String,
}

/// pump.fun creator-fee rewards for a wallet. `collected` (what actually reached
/// it) and `attributed` (what was paid out on the tokens it deployed) are kept
/// deliberately separate — never merge them.
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerRewardsResponse {
    pub wallet: String,
    pub is_deployer: bool,
    /// Tokens attributed to this wallet in our token table — the universe
    /// `attributed` is computed over. NOT the deployer profile's total deploy count.
    pub tokens_in_scope: i64,
    pub collected: DeployerRewardsCollected,
    pub attributed: DeployerRewardsAttributed,
    pub top_tokens: Vec<DeployerRewardsTopToken>,
    pub top_recipients: Vec<DeployerRewardsTopRecipient>,
    pub quote: DeployerRewardsQuote,
    pub coverage: DeployerRewardsCoverage,
}

// ─── Alpha Wallet Intelligence ──────────────────────────────────────────────

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AlphaSort {
    WinRate,
    Pnl,
    Roi,
}

impl AlphaSort {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::WinRate => "win_rate",
            Self::Pnl => "pnl",
            Self::Roi => "roi",
        }
    }
}

pub type AlphaPeriod = AlertPeriod;

#[derive(Debug, Clone, Default, Serialize)]
pub struct AlphaLeaderboardParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<AlphaPeriod>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<AlphaSort>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_bots: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AlphaWalletEntry {
    pub rank: u32,
    pub wallet: String,
    pub tokens_traded: u32,
    pub wins: u32,
    pub losses: u32,
    pub win_rate: Option<f64>,
    pub net_pnl_sol: f64,
    #[serde(default)]
    pub total_sol_bought: Option<f64>,
    #[serde(default)]
    pub total_sol_sold: Option<f64>,
    #[serde(default)]
    pub roi: Option<f64>,
    #[serde(default)]
    pub avg_rank: Option<f64>,
    #[serde(default)]
    pub best_rank: Option<f64>,
    #[serde(default)]
    pub total_buys: Option<u32>,
    #[serde(default)]
    pub total_sells: Option<u32>,
    #[serde(default)]
    pub last_seen: Option<String>,
    #[serde(default)]
    pub bundle_rate: Option<f64>,
    #[serde(default)]
    pub buy_size_stddev: Option<f64>,
    #[serde(default)]
    pub active_hours: Option<f64>,
    #[serde(default)]
    pub bot_confidence: Option<String>,
    /// Early-buyer pairs with unknown realization, excluded from win_rate / net_pnl_sol / roi.
    #[serde(default)]
    pub unknown_realizations: Option<u32>,
    /// SOL bought on those pairs, left out of net_pnl_sol and roi.
    #[serde(default)]
    pub unknown_cost_basis_sol: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AlphaLeaderboardResponse {
    pub leaderboard: Vec<AlphaWalletEntry>,
    pub total: u32,
    pub period: String,
    pub sort: String,
    pub min_tokens: u32,
    pub exclude_bots: bool,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AlphaWalletPosition {
    pub token_mint: String,
    pub token_symbol: Option<String>,
    pub token_name: Option<String>,
    pub first_buy_at: Option<String>,
    pub last_trade_at: Option<String>,
    pub buy_count: u32,
    pub sell_count: u32,
    pub total_bought_sol: f64,
    pub total_sold_sol: f64,
    pub realized_pnl_sol: f64,
    pub roi_pct: Option<f64>,
    pub result: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AlphaWalletBotSignal {
    pub signal: String,
    pub detail: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AlphaWalletSummary {
    #[serde(default)]
    pub tokens_traded: u32,
    #[serde(default)]
    pub wins: u32,
    #[serde(default)]
    pub losses: u32,
    pub win_rate: Option<f64>,
    #[serde(default)]
    pub net_pnl_sol: f64,
    #[serde(default)]
    pub total_vol_sol: f64,
    pub roi: Option<f64>,
    pub avg_rank: Option<f64>,
    pub best_rank: Option<f64>,
    #[serde(default)]
    pub bundle_rate: f64,
    #[serde(default)]
    pub buy_size_stddev: f64,
    pub active_hours: Option<f64>,
    #[serde(default)]
    pub bot_confidence: String,
    #[serde(default)]
    pub night_only_activity: bool,
    #[serde(default)]
    pub wallet: Option<String>,
    #[serde(default)]
    pub total_sol_bought: Option<f64>,
    #[serde(default)]
    pub total_sol_sold: Option<f64>,
    /// Early-buyer pairs with unknown realization, excluded from win_rate / net_pnl_sol / roi.
    #[serde(default)]
    pub unknown_realizations: Option<u32>,
    /// SOL bought on those pairs, left out of net_pnl_sol and roi.
    #[serde(default)]
    pub unknown_cost_basis_sol: Option<f64>,
    #[serde(default)]
    pub total_buys: Option<u32>,
    #[serde(default)]
    pub total_sells: Option<u32>,
    #[serde(default)]
    pub last_seen: Option<String>,
    /// Bot-signal codes, e.g. `fixed_buy_size`, `bundle_entries`, `night_only_activity`.
    #[serde(default)]
    pub bot_signals: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AlphaWalletResponse {
    /// Early-buyer tokens of this wallet (the array the API returns).
    #[serde(default)]
    pub tokens: Vec<AlphaWalletToken>,
    #[serde(default)]
    pub coverage: Option<TokenTradesCoverage>,
    /// Not sent by the API at this level (see `summary.wallet`); kept for compatibility.
    #[serde(default)]
    pub wallet: String,
    pub summary: AlphaWalletSummary,
    /// Not sent by the API; use `tokens`. Kept for compatibility (always empty).
    #[serde(default)]
    pub positions: Vec<AlphaWalletPosition>,
    /// Not sent at this level; see `summary.bot_signals`. Kept for compatibility (always empty).
    #[serde(default)]
    pub bot_signals: Vec<AlphaWalletBotSignal>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AlphaLinkedWallet {
    pub wallet_address: String,
    pub shared_tokens: u32,
    pub similarity_score: f64,
    /// Mean seconds between the paired trades.
    #[serde(default)]
    pub avg_time_diff_secs: Option<f64>,
    /// Mean SOL-size difference between the paired trades.
    #[serde(default)]
    pub avg_sol_diff: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AlphaLinkedResponse {
    pub wallet: String,
    /// Wire key is `linked` (`linked_wallets` accepted for older payloads).
    #[serde(rename = "linked", alias = "linked_wallets", default)]
    pub linked_wallets: Vec<AlphaLinkedWallet>,
    /// Not sent by the API today; kept optional for compatibility.
    #[serde(default)]
    pub total: Option<u32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AlphaCapTableBuyer {
    pub rank: u32,
    pub wallet: String,
    pub first_buy_sol: f64,
    pub first_buy_at: Option<String>,
    pub is_bundle: bool,
    pub is_kol: bool,
    pub kol_name: Option<String>,
    pub bot_confidence: Option<String>,
    pub historical_win_rate: Option<f64>,
    pub historical_pnl_sol: Option<f64>,
    pub historical_tokens: Option<u32>,
    /// No sell observed from this buyer yet.
    #[serde(default)]
    pub still_holding: Option<bool>,
    /// v0.34 — only with `verify_current_balances = true` (ULTRA+).
    #[serde(default)]
    pub balance_now: Option<BalanceNow>,
    /// v0.34 — only with `verify_current_balances = true`:
    /// `verified_nonzero` | `verified_zero` (the balance, unlike `still_holding`).
    #[serde(default)]
    pub holding_status: Option<String>,
    /// v0.34 — only with `verify_current_balances = true`: zero balance
    /// although no sell is on the swap ledger.
    #[serde(default)]
    pub exited_without_sell: Option<bool>,
    /// v0.34 — only with `include_scout_scores = true`; KOL buyers only, as
    /// of their own `first_buy_at` (no hindsight).
    #[serde(default)]
    pub scout_score: Option<CapTableScoutScore>,
    /// `measured` | `unknown_consideration`.
    #[serde(default)]
    pub first_buy_sol_status: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AlphaCapTableSummary {
    pub known_alpha_wallets: u32,
    pub known_kols: u32,
    pub bundle_buyers: u32,
    pub buyer_quality_score: u32,
    pub confidence: String,
    pub signal: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AlphaCapTableResponse {
    pub ranks_completeness: Option<RanksCompleteness>,
    pub mint: String,
    pub buyers: Vec<AlphaCapTableBuyer>,
    pub summary: AlphaCapTableSummary,
    /// v0.23.4 — trade-coverage disclosure (`None` on older cached responses).
    #[serde(default)]
    pub coverage: Option<TokenTradesCoverage>,
    /// v0.34 — only with `include_scout_scores = true`: `ok` | `unavailable` | `timeout` | `error`.
    #[serde(default)]
    pub scout_scores_status: Option<String>,
    /// v0.34 — only with `include_scout_scores = true`: the scout score method.
    #[serde(default)]
    pub scout_scores_note: Option<String>,
    /// v0.34 — only with `verify_current_balances = true`, after EVERY
    /// scored buyer was read.
    #[serde(default)]
    pub onchain_balance_verification: Option<CapTableBalanceVerification>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AlphaBuyerQualityBreakdown {
    pub alpha_wallet_count: u32,
    pub kol_count: u32,
    pub bundle_buyer_count: u32,
    pub avg_historical_win_rate: Option<f64>,
    pub bot_dominated: bool,
    /// First-20 buyers on the rolling dump-cluster list (wallets whose 5+
    /// recent first-20 appearances are exclusively on tokens that peaked
    /// <15 min after deploy; trailing 42d, refreshed daily). Out-of-sample:
    /// 3+ such wallets predicted a sub-15-min peak 94% of the time vs 61%
    /// base. Informational — does not move the score.
    #[serde(default)]
    pub dump_cluster_count: u32,
    /// First-20 buyers with 5+ recent first-20 appearances of any kind.
    /// Alone it predicts nothing; a heavily recycled cohort with
    /// `dump_cluster_count` 0 historically leans runner.
    #[serde(default)]
    pub recycled_early_buyer_count: u32,
}

/// Payload of a `token:graduation` stream event — every pump.fun graduation
/// (bonding curve complete → PumpSwap migration), tracked deployer or not.
/// Delivered on the `token:graduations` WebSocket channel (PRO+).
#[derive(Debug, Clone, Deserialize)]
pub struct GraduationEvent {
    pub token_mint: String,
    pub token_name: Option<String>,
    pub token_symbol: Option<String>,
    pub time_to_bond_minutes: Option<f64>,
    pub deployer_wallet: Option<String>,
    /// `"unranked"` when the deployer is unknown to deployer-hunter.
    pub deployer_tier: String,
    pub market_cap_usd: Option<f64>,
    pub bonded_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AlphaBuyerQualityResponse {
    pub mint: String,
    pub score: u32,
    pub confidence: String,
    pub signal: String,
    pub cached_at: String,
    #[serde(default)]
    pub breakdown: Option<AlphaBuyerQualityBreakdown>,
    #[serde(default)]
    pub note: Option<String>,
    /// v0.23.4 — trade-coverage disclosure (`None` on older cached responses).
    #[serde(default)]
    pub coverage: Option<TokenTradesCoverage>,
    /// Present only when `breakdown.dump_cluster_count >= 1` and a signal-performance bucket exists.
    #[serde(default)]
    pub signal_stats: Option<BuyerQualitySignalStats>,
    /// v0.34 — only with `include_balances = true` (PRO+): what the
    /// dump-cluster early buyers hold NOW, from balances.
    #[serde(default)]
    pub dump_cluster_held_now: Option<DumpClusterHeldNow>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AlphaBuyerQualityBatchResponse {
    pub tokens: Vec<AlphaBuyerQualityResponse>,
    pub count: u32,
    /// Number of mints served from the shared 5-min LRU cache without a DB query.
    pub cache_hits: u32,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

// ─── Token intelligence (/token/{mint}) ─────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
pub struct TokenKolTopBuyer {
    pub name: String,
    pub sol_amount: f64,
    /// ULTRA only — individual KOL wallet address.
    #[serde(default)]
    pub wallet: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TokenKolActivity {
    #[serde(default)]
    pub buying_kols: Option<u32>,
    #[serde(default)]
    pub selling_kols: Option<u32>,
    #[serde(default)]
    pub net_flow_sol: Option<f64>,
    #[serde(default)]
    pub signal: Option<String>,
    #[serde(default)]
    pub top_buyers: Vec<TokenKolTopBuyer>,
    /// false = the KOL aggregate read failed; counts above are null (unknown).
    #[serde(default)]
    pub complete: Option<bool>,
    #[serde(default)]
    pub window_hours: Option<u32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TokenDeployerInfo {
    pub wallet: String,
    pub tier: DeployerTier,
    #[serde(default)]
    pub bonding_rate: Option<f64>,
    #[serde(default)]
    pub total_deployed: Option<u32>,
    #[serde(default)]
    pub total_bonded: Option<u32>,
    #[serde(default)]
    pub recent_bond_rate: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TokenResponseBody {
    pub mint: String,
    #[serde(default)]
    pub price_usd: Option<f64>,
    #[serde(default)]
    pub price_sol: Option<f64>,
    #[serde(default)]
    pub market_cap: Option<f64>,
    #[serde(default)]
    pub volume_24h_usd: Option<f64>,
    #[serde(default)]
    pub volume_24h_sol: Option<f64>,
    #[serde(default)]
    pub trades_24h: Option<u32>,
    #[serde(default)]
    pub last_trade_at: Option<String>,
    /// When the mint first appeared in our indexer.
    #[serde(default)]
    pub first_seen_at: Option<String>,
    #[serde(default)]
    pub age_seconds: Option<u64>,
    #[serde(default)]
    pub is_blacklisted: Option<bool>,
    /// "stablecoin" | "wrapped_sol" | "lst" | "rug" | custom category when blacklisted.
    #[serde(default)]
    pub blacklist_category: Option<String>,
    #[serde(default)]
    pub deployer: Option<TokenDeployerInfo>,
    pub kol_activity: TokenKolActivity,
    /// Liquidity-to-MC ratio (`liquidity_usd / market_cap`). Useful for spotting
    /// thin-liquidity tokens where price impact is high.
    #[serde(default)]
    pub liquidity_to_mc_ratio: Option<f64>,
    /// Total SOL spent by the first-20 buyers of this token.
    #[serde(default)]
    pub launch_cohort_sol: Option<f64>,
    /// Count of first-20 buyers of this token (0–20).
    #[serde(default)]
    pub launch_cohort_size: Option<u32>,
    #[serde(default)]
    pub price_source: Option<String>,
    #[serde(default)]
    pub price_observed_at: Option<String>,
    #[serde(default)]
    pub price_age_seconds: Option<u64>,
    #[serde(default)]
    pub price_is_stale: Option<bool>,
    #[serde(default)]
    pub vwap_price_usd: Option<f64>,
    #[serde(default)]
    pub vwap_price_sol: Option<f64>,
    #[serde(default)]
    pub primary_pool_address: Option<String>,
    /// Token-SUPPLY burn detected (not an LP burn); null = unknown.
    #[serde(default)]
    pub token_supply_burn_detected: Option<bool>,
    /// "verified" | "not_verified" | "unknown".
    #[serde(default)]
    pub lp_burn_status: Option<String>,
    #[serde(default)]
    pub deployer_identity: Option<TokenDeployerIdentity>,
    #[serde(default)]
    pub mc_change_pct: Option<HashMap<String, Option<f64>>>,
    #[serde(default)]
    pub volume_usd: Option<HashMap<String, f64>>,
    #[serde(default)]
    pub mev_volume_pct: Option<HashMap<String, Option<f64>>>,
    #[serde(default)]
    pub history_age_seconds: Option<u64>,
    /// `ok` | `unavailable` | `no_price_reference` | `implausible_vs_price`.
    #[serde(default)]
    pub vwap_status: Option<String>,
    /// Per token on `batch()` items.
    #[serde(default)]
    pub data_contract: Option<DataContract>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TokenResponse {
    pub token: TokenResponseBody,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
    /// `?include=deployer`: the GET /deployer-hunter/{wallet} body for this token's deployer.
    #[serde(default)]
    pub deployer_profile: Option<DeployerProfileResponse>,
    #[serde(default)]
    pub buyer_quality: Option<AlphaBuyerQualityResponse>,
    #[serde(default)]
    pub include_errors: Option<HashMap<String, serde_json::Value>>,
    #[serde(default)]
    pub included: Option<Vec<String>>,
    #[serde(default)]
    pub data_contract: Option<DataContract>,
    /// Only with `include=flow_24h` on ULTRA+.
    #[serde(default)]
    pub flow_24h: Option<TokenFlow24h>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TokenBatchResponse {
    pub tokens: Vec<TokenResponseBody>,
    pub count: u32,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

// ─── Token risk score (/tokens/{mint}/risk) ─────────────────────────────────

/// Overall risk band for a token's rug-risk/safety score.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum RiskBand {
    Safe,
    Caution,
    Danger,
}

impl RiskBand {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Safe => "safe",
            Self::Caution => "caution",
            Self::Danger => "danger",
        }
    }
}

/// Per-factor status within a token risk breakdown.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum RiskFactorStatus {
    Ok,
    Warn,
    Danger,
}

impl RiskFactorStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Warn => "warn",
            Self::Danger => "danger",
        }
    }
}

/// A single contributing factor to a token's risk score.
#[derive(Debug, Clone, Deserialize)]
pub struct RiskFactor {
    /// Stable machine-readable key (e.g. "mint_authority", "liquidity").
    pub key: String,
    /// Human-readable label.
    pub label: String,
    pub status: RiskFactorStatus,
    /// Points this factor contributed to the total risk score.
    pub points: i64,
    /// Explanatory detail for the factor.
    pub detail: String,
}

/// Raw signals the risk score was computed from. Each nullable field is `None`
/// when the underlying data was unavailable at scoring time.
#[derive(Debug, Clone, Deserialize)]
pub struct RiskInputs {
    #[serde(default)]
    pub mint_authority_revoked: Option<bool>,
    #[serde(default)]
    pub freeze_authority_revoked: Option<bool>,
    #[serde(default)]
    pub liquidity_usd: Option<f64>,
    #[serde(default)]
    pub liquidity_to_mc_ratio: Option<f64>,
    #[serde(default)]
    pub transfer_fee_bps: Option<i64>,
    #[serde(default)]
    pub is_token_2022: Option<bool>,
    /// Deprecated alias of `token_supply_burn_detected`.
    #[serde(default)]
    pub burn_detected: Option<bool>,
    #[serde(default)]
    pub token_supply_burn_detected: Option<bool>,
    #[serde(default)]
    pub lp_burn_status: Option<String>,
    #[serde(default)]
    pub launch_cohort_sol: Option<f64>,
    #[serde(default)]
    pub launch_cohort_size: Option<i64>,
    #[serde(default)]
    pub deployer_bonding_rate: Option<f64>,
    #[serde(default)]
    pub deployer_total_deployed: Option<i64>,
    #[serde(default)]
    pub kol_signal: Option<String>,
    #[serde(default)]
    pub is_blacklisted: Option<bool>,
    /// v0.22 — slot-window launch-snipe rollup ([`SniperFootprint`]). `None`
    /// when no rollup exists for the mint; inside it, `data_available = false`
    /// means "not observable", NOT "0 snipes".
    #[serde(default)]
    pub sniper_footprint: Option<SniperFootprint>,
}

/// v0.23 — Deployer (dev) wallet activity block on a token's risk response.
/// Combines the create-tx dev-buy snapshot, the trade-derived dev-sell rollup
/// (~2 min lag), and a live on-chain holdings check answering "is the dev
/// wallet empty NOW". Every field is `None` when the underlying data is
/// unavailable — never a guess.
#[derive(Debug, Clone, Deserialize)]
pub struct RiskDev {
    /// Deployer wallet address (base58).
    #[serde(default)]
    pub wallet: Option<String>,
    /// Launchpad the token deployed on (e.g. `"pumpfun"`).
    #[serde(default)]
    pub launchpad: Option<String>,
    /// Deploy timestamp (ISO 8601).
    #[serde(default)]
    pub deployed_at: Option<String>,
    /// SOL the dev spent in the create-tx buy. `None` on rows pre-dating the
    /// snapshot or on launchpads without it.
    #[serde(default)]
    pub buy_sol: Option<f64>,
    /// Tokens the dev bought in the create tx (UI units).
    #[serde(default)]
    pub buy_tokens: Option<f64>,
    /// Create-tx dev buy as a percent of total supply.
    #[serde(default)]
    pub buy_supply_pct: Option<f64>,
    /// Tokens the dev bought AFTER the create tx (catches the
    /// same-second-separate-tx dev buy the snapshot reads as 0).
    #[serde(default)]
    pub bought_tokens_after: Option<f64>,
    /// Tokens the dev has sold (trade rollup, ~2 min lag).
    #[serde(default)]
    pub sold_tokens: Option<f64>,
    /// SOL the dev received selling (trade rollup, ~2 min lag).
    #[serde(default)]
    pub sold_sol: Option<f64>,
    /// First dev sell timestamp (ISO 8601).
    #[serde(default)]
    pub first_sell_at: Option<String>,
    /// Most recent dev sell timestamp (ISO 8601).
    #[serde(default)]
    pub last_sell_at: Option<String>,
    /// Live on-chain dev holdings of this mint (UI units). `None` = RPC
    /// unavailable right now.
    #[serde(default)]
    pub holdings_tokens: Option<f64>,
    /// `holdings_tokens` as percent of supply — pump.fun only (fixed 1B
    /// denominator); `None` for other launchpads rather than a wrong number.
    #[serde(default)]
    pub holdings_supply_pct: Option<f64>,
    /// `Some(true)` when the dev wallet holds <1 token on-chain right now.
    /// `None` = couldn't check.
    #[serde(default)]
    pub wallet_empty: Option<bool>,
    /// `Some(true)` when on-chain holdings are well below the trade-derived
    /// expectation — tokens likely moved out without a sell. Only computed
    /// when trade coverage exists AND the sell-rollup cursor is fresh;
    /// otherwise `None` (unknown), never a guess.
    #[serde(default)]
    pub transferred_out: Option<bool>,
}

/// Transparent 0–100 token rug-risk/safety score (PRO/ULTRA). Higher = riskier.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenRisk {
    pub mint: String,
    /// 0–100, higher = riskier.
    pub risk_score: u32,
    pub band: RiskBand,
    /// Per-factor breakdown that sums into `risk_score`.
    pub factors: Vec<RiskFactor>,
    /// Raw inputs the score was derived from.
    pub inputs: RiskInputs,
    pub score_version: String,
    /// v0.23 — deployer wallet activity ([`RiskDev`]): dev buy/sell rollup +
    /// live on-chain holdings. `None` when the mint has no tracked deploy row.
    #[serde(default)]
    pub dev: Option<RiskDev>,
    /// v0.23.4 — trade-coverage disclosure (single-mint `/risk` only). Its
    /// `note` names the split: trade-derived sub-fields are launchpad-pipeline
    /// scoped, on-chain sub-fields are unaffected by trade coverage.
    #[serde(default)]
    pub coverage: Option<TokenTradesCoverage>,
    pub as_of: String,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
    #[serde(default)]
    pub assessment: Option<RiskAssessment>,
    /// "ok" | "not_found" | "unavailable".
    #[serde(default)]
    pub dev_status: Option<String>,
    /// Set when a POOL address was passed and the answer is for its mint.
    #[serde(default)]
    pub resolved_from: Option<RiskResolvedFrom>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MintBatchRequest {
    /// 1–50 base58 Solana token mint addresses.
    pub mints: Vec<String>,
}

// ─── Batch token risk (/tokens/batch/risk) ──────────────────────────────────

/// One entry in a [`Token::batch_risk`](crate::api::token::Token::batch_risk)
/// response — either a scored result or an error entry for an untracked mint.
///
/// A scored result populates the risk fields (`risk_score`, `band`, `factors`,
/// `inputs`, `score_version`, `as_of`) exactly like [`TokenRisk`], with `error`
/// set to `None`. An untracked mint comes back as `{ mint, error:
/// Some("not_tracked") }` with the risk fields left `None`/empty — it does
/// **not** fail the batch. Use [`is_error`](Self::is_error), or match on
/// `error`, to tell the two apart.
#[derive(Debug, Clone, Deserialize)]
pub struct BatchRiskResult {
    pub mint: String,
    /// 0–100, higher = riskier. `None` on an error entry.
    #[serde(default)]
    pub risk_score: Option<u32>,
    #[serde(default)]
    pub band: Option<RiskBand>,
    /// Per-factor breakdown that sums into `risk_score`. Empty on an error entry.
    #[serde(default)]
    pub factors: Vec<RiskFactor>,
    /// Raw inputs the score was derived from. `None` on an error entry.
    #[serde(default)]
    pub inputs: Option<RiskInputs>,
    #[serde(default)]
    pub score_version: Option<String>,
    /// ISO-8601 scoring timestamp. `None` on an error entry.
    #[serde(default)]
    pub as_of: Option<String>,
    /// `Some("not_tracked")` when the mint isn't tracked; `None` for a scored result.
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub assessment: Option<RiskAssessment>,
    #[serde(default)]
    pub dev_status: Option<String>,
    #[serde(default)]
    pub code: Option<String>,
    /// Inputs that could not be read (error "unavailable").
    #[serde(default)]
    pub unavailable_inputs: Option<Vec<String>>,
    /// true = safe to retry this mint.
    #[serde(default)]
    pub retryable: Option<bool>,
}

impl BatchRiskResult {
    /// `true` when this entry is an error (untracked mint) rather than a score.
    pub fn is_error(&self) -> bool {
        self.error.is_some()
    }
}

/// Response of [`Token::batch_risk`](crate::api::token::Token::batch_risk).
#[derive(Debug, Clone, Deserialize)]
pub struct BatchRiskResponse {
    /// One entry per unique input mint, in de-duplicated input order.
    pub tokens: Vec<BatchRiskResult>,
    /// Number of unique mints returned.
    pub count: u32,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

// ─── Token bundle intelligence (/tokens/{mint}/bundle) ──────────────────────

/// How a token's early cohort of wallets bought in — the strongest coordination
/// signal detected. `AtomicTx` means multiple wallets bought within a single
/// transaction (a classic bundle); `SameSlot` means they landed in the same
/// slot without sharing a tx; `None` means no coordinated cohort was detected.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BundleKind {
    AtomicTx,
    SameSlot,
    None,
}

impl BundleKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::AtomicTx => "atomic_tx",
            Self::SameSlot => "same_slot",
            Self::None => "none",
        }
    }
}

/// Aggregate summary of the bundled cohort for a token.
#[derive(Debug, Clone, Deserialize)]
pub struct BundleSummary {
    /// Number of wallets in the detected bundle cohort.
    pub wallet_count: u32,
    /// The kind of coordination detected across the cohort.
    pub bundle_kind: BundleKind,
    /// Fraction of supply (0–1) the cohort still holds. `None` when unknown.
    #[serde(default)]
    pub held_ratio: Option<f64>,
    /// Percent of total supply the cohort still holds. `None` when unknown.
    #[serde(default)]
    pub held_pct_of_supply: Option<f64>,
    /// `true` when the entire cohort has fully exited.
    pub fully_exited: bool,
    /// Total buy volume attributed to the cohort.
    pub buy_volume: f64,
    /// Tokens still held by the cohort.
    pub tokens_held: f64,
}

/// A single wallet within a token's bundled cohort. Identity fields
/// (`is_kol`, `kol_name`, `win_rate`, `bot_confidence`) are populated on ULTRA;
/// on lower tiers they may be `None`.
#[derive(Debug, Clone, Deserialize)]
pub struct BundleWallet {
    /// 1-based rank within the cohort (by holdings / buy volume).
    pub rank: u32,
    pub wallet: String,
    /// Fraction of supply (0–1) this wallet still holds. `None` when unknown.
    #[serde(default)]
    pub held_ratio: Option<f64>,
    /// `true` when this wallet has sold any of its position.
    pub has_sold: bool,
    /// `true` when this wallet bought in the same atomic transaction as the cohort.
    pub atomic: bool,
    /// `true` when this wallet is a tracked KOL.
    pub is_kol: bool,
    /// KOL display name. `None` on lower tiers or when not a KOL.
    #[serde(default)]
    pub kol_name: Option<String>,
    /// KOL win rate. `None` on lower tiers or when unavailable.
    #[serde(default)]
    pub win_rate: Option<f64>,
    /// Bot-confidence classification. `None` on lower tiers or when unavailable.
    #[serde(default)]
    pub bot_confidence: Option<String>,
    /// Tokens still held by this wallet.
    pub tokens_held: f64,
    /// v0.34 — only with `include_balances = true`: this wallet's CURRENT
    /// balance of the mint. `None` when the cohort read failed.
    #[serde(default)]
    pub balance_now: Option<BalanceNow>,
}

/// Bundle intelligence for a token (PRO/ULTRA): detects wallets that bought in
/// the same atomic transaction or same slot, how much of supply they still
/// hold, and whether they've fully exited. **ULTRA** populates the per-wallet
/// identity fields; lower tiers may return an empty `wallets` array.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenBundle {
    pub mint: String,
    /// Aggregate summary of the bundled cohort.
    pub bundle: BundleSummary,
    /// Per-wallet breakdown of the cohort. Empty on lower tiers.
    #[serde(default)]
    pub wallets: Vec<BundleWallet>,
    /// v0.34 — only with `include_balances = true` (PRO+): the cohort's
    /// CURRENT balances, next to the swap-derived `bundle.*` figures.
    #[serde(default)]
    pub held_now: Option<HeldNow>,
    /// v0.23.4 — trade-coverage disclosure (`None` on older cached responses).
    #[serde(default)]
    pub coverage: Option<TokenTradesCoverage>,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

// ─── Token pools (/tokens/{mint}/pools) ─────────────────────────────────────

/// A single liquidity pool for a token across a DEX.
#[derive(Debug, Clone, Deserialize)]
pub struct Pool {
    pub pool_address: String,
    pub dex: String,
    pub quote_mint: String,
    /// Pool liquidity in USD. `None` when unknown.
    #[serde(default)]
    pub liquidity_usd: Option<f64>,
    /// Last observed price in SOL. `None` when unknown.
    #[serde(default)]
    pub last_price_sol: Option<f64>,
    /// Timestamp of the last swap (ISO 8601). `None` when unknown.
    #[serde(default)]
    pub last_swap_at: Option<String>,
    /// AMM identifier for the pool. `None` when unavailable.
    #[serde(default)]
    pub amm_id: Option<String>,
    /// `true` when the pool is currently active.
    pub is_active: bool,
}

/// Aggregate summary across all of a token's pools.
#[derive(Debug, Clone, Deserialize)]
pub struct PoolsSummary {
    pub pool_count: i64,
    pub active_pool_count: i64,
    pub dex_count: i64,
    pub dexes: Vec<String>,
    /// Total liquidity across all pools in USD. `None` when unknown.
    #[serde(default)]
    pub total_liquidity_usd: Option<f64>,
    /// Address of the primary (deepest) pool. `None` when unknown.
    #[serde(default)]
    pub primary_pool: Option<String>,
    /// DEX of the primary pool. `None` when unknown.
    #[serde(default)]
    pub primary_dex: Option<String>,
    /// Share of total liquidity held by the top pool (percent). `None` when unknown.
    #[serde(default)]
    pub top_pool_share_pct: Option<f64>,
}

/// All liquidity pools for a token plus an aggregate summary.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenPoolsResponse {
    pub mint: String,
    pub pools: Vec<Pool>,
    pub summary: PoolsSummary,
}

// ─── Token holders (/tokens/{mint}/holders) ─────────────────────────────────

/// Wallet-intelligence label on a live holder. Labels come from MadeOnSol's
/// swap-ledger data — an empty `labels` vec means "unknown to us", NOT
/// "verified clean". `Other` catches labels added after this crate shipped.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum HolderLabel {
    Deployer,
    Kol,
    EarlyBuyer,
    Buyer,
    Bundle,
    Bot,
    DumpCluster,
    /// v0.34 — only with `include_wallet_flags = true`.
    Sniper,
    /// v0.34 — only with `include_wallet_flags = true`.
    BundlerWallet,
    /// v0.34 — only with `include_wallet_flags = true`.
    Dumper,
    /// v0.34 — only with `include_wallet_flags = true`.
    AlphaTracked,
    #[serde(other)]
    Other,
}

/// Why an owner was excluded from the circulating denominator and listed in
/// `excluded`: `Pool` = vault authority of a known pool (`dex` + `pool_address`
/// set); `BondingCurve` = pump.fun / LaunchLab curve; `Burn` = incinerator /
/// system program; `ProgramAccount` = an off-curve owner we could not attribute
/// to a known pool (vault, escrow, staking, unknown pool).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum HolderExcludedReason {
    Pool,
    BondingCurve,
    Burn,
    ProgramAccount,
    #[serde(other)]
    Other,
}

/// How the holder set was read. `GetProgramAccountsCensus` = full mint-scoped
/// census (exact `holder_count`, ranks 1–100 retained).
/// `GetTokenLargestAccounts` = the top-20 fallback used only when the provider
/// refuses the census for a mega-cap mint (`holder_count: None`,
/// `source.census_fallback_reason` set).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum HoldersMethod {
    #[serde(rename = "getProgramAccounts_census")]
    GetProgramAccountsCensus,
    #[serde(rename = "getTokenLargestAccounts")]
    GetTokenLargestAccounts,
    #[serde(other)]
    Other,
}

/// One disclosed holder — token accounts merged per owner wallet.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenHolder {
    /// 1-based rank by balance among non-excluded owners.
    pub rank: i64,
    /// Owner wallet (owner of the token account(s)).
    pub owner: String,
    /// Every non-zero token account of this owner for the mint.
    #[serde(default)]
    pub token_accounts: Vec<String>,
    /// Raw u64 balance as a decimal STRING — never a float. Parse with
    /// `amount_raw.parse::<u64>()` / `u128`.
    pub amount_raw: String,
    /// UI amount (`amount_raw / 10^decimals`); `None` when decimals are unknown.
    #[serde(default)]
    pub amount: Option<f64>,
    /// Share of TOTAL supply, 0–100.
    #[serde(default)]
    pub pct_of_supply: Option<f64>,
    /// Share of circulating supply (total minus pools/curves/burns), 0–100.
    #[serde(default)]
    pub pct_of_circulating: Option<f64>,
    /// MadeOnSol labels. Empty = unknown to us, not verified clean.
    #[serde(default)]
    pub labels: Vec<HolderLabel>,
    #[serde(default)]
    pub kol_name: Option<String>,
    /// This owner's rank in the token's early-buyer cohort, if any.
    #[serde(default)]
    pub early_buyer_rank: Option<i64>,
    /// Alpha-wallet classifier enum (`"none"`/`"low"`/`"medium"`/`"high"`), not a number.
    #[serde(default)]
    pub bot_confidence: Option<String>,
    #[serde(default)]
    pub historical_win_rate: Option<f64>,
    /// v0.34 — only with `include_wallet_flags = true`; `None` when the flag
    /// sources were unavailable.
    #[serde(default)]
    pub wallet_flags: Option<HolderWalletFlags>,
}

/// An owner excluded from the circulating denominator (pool / bonding curve /
/// burn / unattributed program account), NAMED where possible.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenHoldersExcluded {
    pub owner: String,
    #[serde(default)]
    pub token_accounts: Vec<String>,
    /// Raw u64 balance as a decimal STRING — never a float.
    pub amount_raw: String,
    /// Share of TOTAL supply, 0–100.
    #[serde(default)]
    pub pct_of_supply: Option<f64>,
    pub reason: HolderExcludedReason,
    /// pumpfun | pumpswap | raydium | launchlab | meteora | orca | jupiter — when named.
    #[serde(default)]
    pub dex: Option<String>,
    #[serde(default)]
    pub pool_address: Option<String>,
}

/// Concentration over the FULL owner set — tier only governs how many ranks
/// are disclosed in `holders`; these numbers are identical on
/// PRO/ULTRA/BUSINESS. All `*_share` / `*_pct` values are 0–100 (or `None`
/// when the denominator is unknown).
#[derive(Debug, Clone, Deserialize)]
pub struct TokenHoldersConcentration {
    /// Exact distinct non-zero owners minus excluded pools/curves/burns, at
    /// `slot` (census). `None` ONLY when the provider refused the census (see
    /// `source.census_fallback_reason`) — never estimated from trades.
    #[serde(default)]
    pub holder_count: Option<i64>,
    /// `"census"` when `holder_count` is exact; `None` on the top-20 fallback.
    #[serde(default)]
    pub holder_count_source: Option<String>,
    #[serde(default)]
    pub token_accounts_nonzero: Option<i64>,
    /// Total supply, raw u64 as a string.
    #[serde(default)]
    pub supply_raw: Option<String>,
    /// Supply minus excluded owners, raw u64 as a string.
    #[serde(default)]
    pub circulating_raw: Option<String>,
    #[serde(default)]
    pub decimals: Option<i64>,
    /// Shares of CIRCULATING supply held by ranks 1 / 1–10 / 1–20.
    #[serde(default)]
    pub top1_share: Option<f64>,
    #[serde(default)]
    pub top10_share: Option<f64>,
    #[serde(default)]
    pub top20_share: Option<f64>,
    /// Census only — `None` on the top-20 fallback.
    #[serde(default)]
    pub top50_share: Option<f64>,
    /// Census only — `None` on the top-20 fallback.
    #[serde(default)]
    pub top100_share: Option<f64>,
    /// Share of TOTAL supply in excluded owners (= pool_pct + burned_pct + program_pct).
    #[serde(default)]
    pub pool_and_program_pct: Option<f64>,
    /// Share of total supply in NAMED pools + bonding curves.
    #[serde(default)]
    pub pool_pct: Option<f64>,
    /// Share of total supply at burn addresses.
    #[serde(default)]
    pub burned_pct: Option<f64>,
    /// Share of total supply held by off-curve owners we could not attribute.
    #[serde(default)]
    pub program_pct: Option<f64>,
    /// Shares of circulating supply held by labelled cohorts.
    #[serde(default)]
    pub deployer_pct: Option<f64>,
    #[serde(default)]
    pub kol_pct: Option<f64>,
    #[serde(default)]
    pub early_buyer_pct: Option<f64>,
    #[serde(default)]
    pub bundle_pct: Option<f64>,
    #[serde(default)]
    pub bot_pct: Option<f64>,
    #[serde(default)]
    pub dump_cluster_pct: Option<f64>,
    #[serde(default)]
    pub distinct_owners_in_top20: i64,
    /// How many ranked owners the scan retained (≤100 census, ≤20 fallback).
    #[serde(default)]
    pub ranked_owners_available: i64,
}

/// Tracked deployer of the mint, when known.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenHoldersDeployer {
    pub wallet: String,
    pub tier: String,
    #[serde(default)]
    pub bonding_rate: Option<f64>,
}

/// How the holder set was produced.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenHoldersSource {
    pub method: HoldersMethod,
    /// SPL Token or Token-2022 program id the mint lives under (pump.fun = Token-2022).
    #[serde(default)]
    pub token_program: Option<String>,
    /// Ranks retained by the scan: 100 (census) or 20 (fallback).
    #[serde(default)]
    pub rpc_cap: i64,
    #[serde(default)]
    pub commitment: String,
    #[serde(default)]
    pub scan_ms: i64,
    /// Set when the census was refused and the top-20 fallback was served.
    #[serde(default)]
    pub census_fallback_reason: Option<String>,
    #[serde(default)]
    pub note: String,
}

/// `GET /tokens/{mint}/holders` — live holder census + concentration for a
/// Solana mint, read from the ledger at `confirmed` (who holds NOW, as
/// opposed to `alpha.cap_table`, which is who bought first).
#[derive(Debug, Clone, Deserialize)]
pub struct TokenHoldersResponse {
    pub mint: String,
    /// Ledger slot the holder set was read at.
    pub slot: i64,
    pub as_of: String,
    /// Disclosed ranks: PRO 1–10, ULTRA 1–50, BUSINESS 1–100 (≤20 on the fallback).
    #[serde(default)]
    pub holders: Vec<TokenHolder>,
    pub count: i64,
    /// Rank cap for your tier: 10 PRO, 50 ULTRA, 100 BUSINESS.
    pub disclosed: i64,
    /// Pools / bonding curves / burns / unattributed program accounts —
    /// excluded from the circulating denominator, named where possible.
    #[serde(default)]
    pub excluded: Vec<TokenHoldersExcluded>,
    pub concentration: TokenHoldersConcentration,
    #[serde(default)]
    pub deployer: Option<TokenHoldersDeployer>,
    pub source: TokenHoldersSource,
    /// v0.34 — only with `include_wallet_flags = true`.
    #[serde(default)]
    pub wallet_flags_meta: Option<WalletFlagsMeta>,
    #[serde(default)]
    pub data_contract: Option<DataContract>,
    #[serde(default)]
    pub upgrade_hint: Option<UpgradeHint>,
    /// `source=index` answers only: why `excluded` is empty (the index does not
    /// publish excluded owners).
    #[serde(default)]
    pub excluded_reason: Option<String>,
}

// ─── Token locks & vesting (/tokens/{mint}/locks, /tokens/locks, /tokens/unlocks) — v0.26 ───

/// Locker program a lock / vesting contract lives in. `Other` catches
/// programs added after this crate shipped.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LockProgram {
    Streamflow,
    JupiterLock,
    BonfidaVesting,
    /// Smithii vesting (withdrawals not exposed: `withdrawn_tracked` false).
    SmithiiVesting,
    /// Sablier Lockup stream; the recipient is the proven stream-NFT holder (see `holder_status`).
    SablierLockup,
    #[serde(other)]
    Other,
}

impl LockProgram {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Streamflow => "streamflow",
            Self::JupiterLock => "jupiter_lock",
            Self::BonfidaVesting => "bonfida_vesting",
            Self::SmithiiVesting => "smithii_vesting",
            Self::SablierLockup => "sablier_lockup",
            Self::Other => "other",
        }
    }
}

/// `Lock` = the whole amount unlocks at one date; `Vesting` = cliff and/or
/// periodic release (Streamflow's own lock-vs-vesting rule is mirrored).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LockKind {
    Lock,
    Vesting,
    #[serde(other)]
    Other,
}

/// Contract status, derived at request time from the schedule and the
/// on-chain withdrawn / cancelled / closed state.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LockStatus {
    Active,
    Completed,
    Cancelled,
    Closed,
    #[serde(other)]
    Other,
}

/// Kind of unlock event: `Cliff` (cliff amount released), `Period` (one
/// periodic release, period ≥ 1h), `Final` (last release / end of schedule),
/// `Tranche` (Bonfida schedule tranche).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UnlockEventKind {
    Cliff,
    Period,
    Final,
    Tranche,
    #[serde(other)]
    Other,
}

/// Window for [`Token::unlocks`](crate::api::token::Token::unlocks)
/// (`within=`). Defaults to `7d` server-side when unset.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum UnlockWindow {
    #[serde(rename = "1h")]
    H1,
    #[serde(rename = "6h")]
    H6,
    #[serde(rename = "24h")]
    H24,
    #[serde(rename = "3d")]
    D3,
    #[default]
    #[serde(rename = "7d")]
    D7,
    #[serde(rename = "14d")]
    D14,
    #[serde(rename = "30d")]
    D30,
    #[serde(rename = "90d")]
    D90,
}

impl UnlockWindow {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::H1 => "1h",
            Self::H6 => "6h",
            Self::H24 => "24h",
            Self::D3 => "3d",
            Self::D7 => "7d",
            Self::D14 => "14d",
            Self::D30 => "30d",
            Self::D90 => "90d",
        }
    }
}

/// Sort order for [`Token::unlocks`](crate::api::token::Token::unlocks).
/// Defaults to [`UnlocksSort::Soonest`] server-side when unset.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum UnlocksSort {
    #[default]
    Soonest,
    LargestUsd,
    LargestPct,
}

impl UnlocksSort {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Soonest => "soonest",
            Self::LargestUsd => "largest_usd",
            Self::LargestPct => "largest_pct",
        }
    }
}

/// Mint facts + price attached to lock responses. `decimals` / `supply` come
/// from the SPL Mint account (most locked tokens are outside the pump/DEX
/// universe), `price_usd` / `market_cap_usd` from MadeOnSol price data — all
/// `None` when unknown. `facts_resolved` (per-mint response only) is `false`
/// while decimals/supply are still unresolved, in which case every ui / usd /
/// pct field on the rows is `None`.
#[derive(Debug, Clone, Deserialize)]
pub struct LockTokenInfo {
    #[serde(default)]
    pub symbol: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub decimals: Option<i64>,
    #[serde(default)]
    pub price_usd: Option<f64>,
    /// UI-scaled total supply (per-mint response only).
    #[serde(default)]
    pub supply: Option<f64>,
    #[serde(default)]
    pub market_cap_usd: Option<f64>,
    /// Per-mint response only; absent (`false`) on feed / unlock rows.
    #[serde(default)]
    pub facts_resolved: bool,
}

/// The next unlock event of a contract (or, in
/// [`TokenLocksSummary::next_unlock`], the nearest one across all contracts —
/// then `lock_account` names it).
#[derive(Debug, Clone, Deserialize)]
pub struct LockNextUnlock {
    /// ISO 8601.
    pub at: String,
    pub kind: UnlockEventKind,
    /// Base units as a decimal STRING — never a float.
    pub amount_raw: String,
    #[serde(default)]
    pub amount: Option<f64>,
    #[serde(default)]
    pub amount_usd: Option<f64>,
    /// Only on the summary-level `next_unlock`.
    #[serde(default)]
    pub lock_account: Option<String>,
}

/// One on-chain lock / vesting contract with a live-derived view. Every
/// `*_raw` field is base units as a decimal STRING; the ui (`amount`,
/// `locked`, …), `*_usd` and `*_pct_of_supply` companions are `None` when
/// decimals or price are unknown.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenLock {
    /// The contract account (Streamflow stream / Jupiter `VestingEscrow` /
    /// Bonfida vesting account).
    pub lock_account: String,
    pub program: LockProgram,
    /// Server 2026-10-02 — who runs the locker and how sure the server is.
    /// `None` on older servers.
    #[serde(default)]
    pub provider: Option<TokenLockProvider>,
    /// Server 2026-10-02 — Solana Explorer links for the lock account and the
    /// creation tx.
    #[serde(default)]
    pub explorer: Option<TokenLockExplorer>,
    pub kind: LockKind,
    /// Derived at request time.
    pub status: LockStatus,
    pub mint: String,
    /// Creator / locker (Bonfida has none on-chain).
    #[serde(default)]
    pub sender: Option<String>,
    /// Beneficiary. `sablier_lockup`: the CURRENT proven stream-NFT holder only
    /// (`None` when not currently proven, see `holder_status`). `smithii_vesting`:
    /// `None` for merkle receivers.
    #[serde(default)]
    pub recipient: Option<String>,
    /// Server 2026-10-03 — `sablier_lockup` only (`None` for other programs):
    /// `current` | `lost_proof` | `never_proven` | `burned` | `anomaly` (fail closed).
    #[serde(default)]
    pub holder_status: Option<String>,
    /// Server 2026-10-03 — `sablier_lockup` only: the last holder a verifying read
    /// proved (provenance, NOT the recipient unless `holder_status` is `current`).
    #[serde(default)]
    pub last_proven_holder: Option<String>,
    /// Server 2026-10-03 — `sablier_lockup` only: slot of the read that last proved
    /// `last_proven_holder`.
    #[serde(default)]
    pub holder_proven_at_slot: Option<i64>,
    #[serde(default)]
    pub name: Option<String>,
    /// Deposited amount, base units.
    pub amount_raw: String,
    #[serde(default)]
    pub amount: Option<f64>,
    #[serde(default)]
    pub amount_usd: Option<f64>,
    /// Server 2026-10-02 — the token price behind every `*_usd` field
    /// (`None` when unknown, stale or phantom).
    #[serde(default)]
    pub price_usd: Option<f64>,
    /// % of CURRENT supply; `None` when unknown or above 100.5.
    #[serde(default)]
    pub amount_pct_of_supply: Option<f64>,
    /// Still locked right now (amount − unlocked-so-far); `"0"` unless active.
    pub locked_raw: String,
    #[serde(default)]
    pub locked: Option<f64>,
    #[serde(default)]
    pub locked_usd: Option<f64>,
    #[serde(default)]
    pub locked_pct_of_supply: Option<f64>,
    pub unlocked_raw: String,
    #[serde(default)]
    pub unlocked: Option<f64>,
    /// Claimed so far; `None` when the program does not expose it
    /// (`withdrawn_tracked` false: `smithii_vesting`).
    #[serde(default)]
    pub withdrawn_raw: Option<String>,
    #[serde(default)]
    pub withdrawn: Option<f64>,
    /// Server 2026-10-03 — `Some(false)` = withdrawn / claimable are unknown
    /// (`None`), not zero. `None` on older servers (= tracked).
    #[serde(default)]
    pub withdrawn_tracked: Option<bool>,
    /// Unlocked but not yet withdrawn; `None` when withdrawn is not tracked.
    #[serde(default)]
    pub claimable_raw: Option<String>,
    #[serde(default)]
    pub claimable: Option<f64>,
    #[serde(default)]
    pub start_at: Option<String>,
    #[serde(default)]
    pub cliff_at: Option<String>,
    /// Fully unlocked at; `None` = perpetual / no schedule.
    #[serde(default)]
    pub end_at: Option<String>,
    /// Server 2026-10-02 — seconds until fully unlocked (>= 0); 0 once
    /// completed; `None` when perpetual or cancelled / closed.
    #[serde(default)]
    pub seconds_until_end: Option<i64>,
    /// Server 2026-10-02 — seconds until `next_unlock.at` (>= 0).
    #[serde(default)]
    pub seconds_until_next_unlock: Option<i64>,
    #[serde(default)]
    pub period_seconds: Option<i64>,
    /// `true` when period < 1h (per-second stream).
    #[serde(default)]
    pub continuous: bool,
    #[serde(default)]
    pub amount_per_period_raw: Option<String>,
    #[serde(default)]
    pub amount_per_period: Option<f64>,
    #[serde(default)]
    pub cliff_amount_raw: Option<String>,
    #[serde(default)]
    pub cliff_amount: Option<f64>,
    #[serde(default)]
    pub perpetual: bool,
    #[serde(default)]
    pub next_unlock: Option<LockNextUnlock>,
    /// Bonfida vesting only: the tranche list (`None` on other programs).
    #[serde(default)]
    pub schedule: Option<Vec<TokenLockTranche>>,
    /// The locker can cancel — funds are locked against the recipient, not
    /// the locker. A cancelable lock is a weaker promise.
    #[serde(default)]
    pub cancelable_by_sender: Option<bool>,
    #[serde(default)]
    pub cancelable_by_recipient: Option<bool>,
    #[serde(default)]
    pub transferable: Option<bool>,
    #[serde(default)]
    pub can_topup: Option<bool>,
    #[serde(default)]
    pub cancelled_at: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
    /// Backfilled row with no on-chain creation time (Jupiter Lock).
    #[serde(default)]
    pub created_at_estimated: bool,
    #[serde(default)]
    pub tx_signature: Option<String>,
    /// Per-row token block — present on [`TokenLocksFeedResponse`] rows only
    /// (the per-mint response carries one [`TokenLocksResponse::token`]).
    #[serde(default)]
    pub token: Option<LockTokenInfo>,
}

/// Who runs a lock contract, and how sure the server is (server 2026-10-02).
/// `identity`: `"verified"` = a known provider deployment (by program id);
/// `"compatible"` = only the shape matches a known provider
/// (`compatible_with`), the operator is NOT identified; `"unverified"` =
/// unknown program. `id` / `website_url` are `None` unless verified;
/// `lock_url` is always `None` for the Solana providers (never guessed).
#[derive(Debug, Clone, Deserialize)]
pub struct TokenLockProvider {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    pub identity: String,
    #[serde(default)]
    pub compatible_with: Option<String>,
    #[serde(default)]
    pub website_url: Option<String>,
    #[serde(default)]
    pub lock_url: Option<String>,
}

/// Independent on-chain evidence on Solana Explorer (server 2026-10-02).
#[derive(Debug, Clone, Deserialize)]
pub struct TokenLockExplorer {
    #[serde(default)]
    pub lock_account_url: Option<String>,
    #[serde(default)]
    pub creation_tx_url: Option<String>,
}

/// One Bonfida vesting tranche ([`TokenLock::schedule`]).
#[derive(Debug, Clone, Deserialize)]
pub struct TokenLockTranche {
    #[serde(default)]
    pub release_at: Option<String>,
    /// Base units as a decimal string.
    pub amount_raw: String,
}

/// Roll-up over every contract on the mint (the `status` / `program` filters
/// narrow the `locks` list, never the summary).
#[derive(Debug, Clone, Deserialize)]
pub struct TokenLocksSummary {
    /// Exact count of contracts on the mint.
    pub lock_count: i64,
    /// `false` when the mint holds more than 5000 contracts — totals then
    /// cover the newest 5000 (`rows_considered`).
    #[serde(default = "default_true")]
    pub complete: bool,
    #[serde(default)]
    pub rows_considered: i64,
    #[serde(default)]
    pub active_count: i64,
    #[serde(default)]
    pub by_program: HashMap<String, i64>,
    #[serde(default)]
    pub by_kind: HashMap<String, i64>,
    #[serde(default)]
    pub distinct_lockers: i64,
    /// Base units as a decimal STRING.
    pub locked_raw: String,
    #[serde(default)]
    pub locked: Option<f64>,
    #[serde(default)]
    pub locked_usd: Option<f64>,
    #[serde(default)]
    pub locked_pct_of_supply: Option<f64>,
    pub deposited_raw: String,
    #[serde(default)]
    pub deposited: Option<f64>,
    #[serde(default)]
    pub deposited_usd: Option<f64>,
    /// Forward unlock schedule — total releasing in the next 7 days.
    pub unlocking_7d_raw: String,
    #[serde(default)]
    pub unlocking_7d: Option<f64>,
    #[serde(default)]
    pub unlocking_7d_usd: Option<f64>,
    #[serde(default)]
    pub unlocking_7d_pct_of_supply: Option<f64>,
    /// Forward unlock schedule — total releasing in the next 30 days.
    pub unlocking_30d_raw: String,
    #[serde(default)]
    pub unlocking_30d: Option<f64>,
    #[serde(default)]
    pub unlocking_30d_usd: Option<f64>,
    #[serde(default)]
    pub unlocking_30d_pct_of_supply: Option<f64>,
    /// Nearest next unlock across all active contracts (`lock_account` set).
    #[serde(default)]
    pub next_unlock: Option<LockNextUnlock>,
    /// Active contracts the sender can still cancel.
    #[serde(default)]
    pub active_cancelable_by_sender: i64,
}

fn default_true() -> bool {
    true
}

/// `GET /tokens/{mint}/locks` — every lock / vesting contract on a mint
/// (Streamflow, Jupiter Lock, Bonfida vesting) + summary. **LP locks are not
/// included.**
#[derive(Debug, Clone, Deserialize)]
pub struct TokenLocksResponse {
    pub mint: String,
    pub token: LockTokenInfo,
    pub summary: TokenLocksSummary,
    #[serde(default)]
    pub locks: Vec<TokenLock>,
    #[serde(default)]
    pub meta: Option<serde_json::Value>,
}

/// Query params for [`Token::locks`](crate::api::token::Token::locks).
/// Unset fields are omitted from the query string.
#[derive(Debug, Clone, Default, Serialize)]
pub struct TokenLocksParams {
    /// Filter the list (the summary always covers all rows).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<LockStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub program: Option<LockProgram>,
    /// 1–500; default 200.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// Query params for [`Token::locks_feed`](crate::api::token::Token::locks_feed).
/// Unset fields are omitted from the query string.
#[derive(Debug, Clone, Default, Serialize)]
pub struct TokenLocksFeedParams {
    /// ISO 8601 — only contracts created after this instant (use
    /// `pagination.next_since` to poll forward).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// ISO 8601 — page back: only contracts created before this instant
    /// (use `pagination.next_before`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    /// Opaque `pagination.next_cursor` from the previous page: strict
    /// (created_at, id) keyset, no repeats, no skips. Not combinable with
    /// `before` (prefer this over `before`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mint: Option<String>,
    /// Creator / locker wallet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipient: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub program: Option<LockProgram>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<LockKind>,
    /// Post-filter (×4 over-fetch).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<LockStatus>,
    /// Deposited amount ≥ USD (needs a known price). Post-filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_usd: Option<f64>,
    /// Deposited amount ≥ this % of supply, 0–100. Post-filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_pct_of_supply: Option<f64>,
    /// Include backfilled Jupiter Lock rows that have no on-chain creation
    /// time (`created_at_estimated`); excluded by default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_estimated: Option<bool>,
    /// 1–100; default 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// Time-cursor pagination shared by the lock feed and the fee-claim feed:
/// pass `next_since` back as `since` to poll forward, `next_before` as
/// `before` to page back.
#[derive(Debug, Clone, Deserialize)]
pub struct TimeCursorPagination {
    pub limit: u32,
    pub count: u32,
    pub has_more: bool,
    #[serde(default)]
    pub next_since: Option<String>,
    #[serde(default)]
    pub next_before: Option<String>,
    /// Locks feed — pass as `cursor` to page back without skipping
    /// same-timestamp rows; `None` = end (or an older server).
    #[serde(default)]
    pub next_cursor: Option<String>,
    /// Present when a post-filter (min_usd / min_pct_of_supply / status) was scanned.
    #[serde(default)]
    pub post_filtered: Option<bool>,
    #[serde(default)]
    pub scanned: Option<u64>,
    #[serde(default)]
    pub scan_truncated: Option<bool>,
    #[serde(default)]
    pub scan_budget: Option<u64>,
}

/// WebSocket pointer attached to feed responses that are also pushed live —
/// `channel` is what to put in the subscribe frame (`token:locks`,
/// `token:fee_claims`), `url` the stream endpoint.
#[derive(Debug, Clone, Deserialize)]
pub struct StreamPointer {
    pub channel: String,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub token_endpoint: Option<String>,
    #[serde(default)]
    pub subscribe: Option<serde_json::Value>,
    #[serde(default)]
    pub note: Option<String>,
}

/// `GET /tokens/locks` — cross-token feed of NEW lock / vesting contracts,
/// newest first. Same rows as [`TokenLocksResponse::locks`] plus a per-row
/// [`TokenLock::token`] block. Pushed live as `token:lock` on the
/// `token:locks` channel ([`TokenLockEvent`]).
#[derive(Debug, Clone, Deserialize)]
pub struct TokenLocksFeedResponse {
    #[serde(default)]
    pub locks: Vec<TokenLock>,
    pub pagination: TimeCursorPagination,
    /// `"mint_facts:<table>"` when a per-mint enrichment read failed; those
    /// rows' usd / ui / pct are `None` (unknown), not zero.
    #[serde(default)]
    pub degraded_fields: Option<Vec<String>>,
    #[serde(default)]
    pub stream: Option<StreamPointer>,
    #[serde(default)]
    pub meta: Option<serde_json::Value>,
}

/// Query params for [`Token::unlocks`](crate::api::token::Token::unlocks).
/// Unset fields are omitted from the query string.
#[derive(Debug, Clone, Default, Serialize)]
pub struct TokenUnlocksParams {
    /// Window; default `7d`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub within: Option<UnlockWindow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub program: Option<LockProgram>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<LockKind>,
    /// Next-event amount ≥ USD (needs a known price).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_usd: Option<f64>,
    /// Next-event amount ≥ this % of supply, 0–100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_pct_of_supply: Option<f64>,
    /// Default `soonest`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<UnlocksSort>,
    /// 1–200; default 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// The `[from, to]` window an unlock query covered.
#[derive(Debug, Clone, Deserialize)]
pub struct UnlockWindowInfo {
    /// Echo of `within` (`"7d"` …).
    pub within: String,
    pub from: String,
    pub to: String,
}

/// The contract an unlock event belongs to — a subset of a [`TokenLock`] row.
#[derive(Debug, Clone, Deserialize)]
pub struct UnlockLockRef {
    pub lock_account: String,
    pub program: LockProgram,
    pub kind: LockKind,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub sender: Option<String>,
    #[serde(default)]
    pub recipient: Option<String>,
    /// Deposited amount, base units as a decimal STRING.
    pub amount_raw: String,
    #[serde(default)]
    pub amount: Option<f64>,
    #[serde(default)]
    pub amount_usd: Option<f64>,
    /// Still locked right now, base units.
    pub locked_raw: String,
    #[serde(default)]
    pub locked: Option<f64>,
    #[serde(default)]
    pub locked_usd: Option<f64>,
    #[serde(default)]
    pub cliff_at: Option<String>,
    #[serde(default)]
    pub end_at: Option<String>,
    #[serde(default)]
    pub period_seconds: Option<i64>,
    #[serde(default)]
    pub continuous: bool,
    #[serde(default)]
    pub cancelable_by_sender: Option<bool>,
}

/// One upcoming unlock event: an active contract's NEXT release inside the
/// window (`amount_*`) plus that contract's total release over the whole
/// window (`window_amount_*`). Base units are decimal STRINGS; ui / usd /
/// pct are `None` when decimals or price are unknown.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenUnlock {
    /// ISO 8601.
    pub unlock_at: String,
    /// Seconds from the request instant until `unlock_at`.
    pub in_seconds: i64,
    pub event: UnlockEventKind,
    pub amount_raw: String,
    #[serde(default)]
    pub amount: Option<f64>,
    #[serde(default)]
    pub amount_usd: Option<f64>,
    #[serde(default)]
    pub amount_pct_of_supply: Option<f64>,
    pub window_amount_raw: String,
    #[serde(default)]
    pub window_amount: Option<f64>,
    #[serde(default)]
    pub window_amount_usd: Option<f64>,
    #[serde(default)]
    pub window_amount_pct_of_supply: Option<f64>,
    pub mint: String,
    pub token: LockTokenInfo,
    pub lock: UnlockLockRef,
}

/// Pagination block of [`TokenUnlocksResponse`]. `total_in_window` counts
/// every matching event in the window, not just the returned page.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenUnlocksPagination {
    pub limit: u32,
    pub count: u32,
    pub total_in_window: i64,
    pub has_more: bool,
}

/// `GET /tokens/unlocks` — upcoming unlock events across all active
/// contracts inside a window. Continuous per-second streams (Streamflow
/// payroll) contribute only their cliff / final events.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenUnlocksResponse {
    pub window: UnlockWindowInfo,
    #[serde(default)]
    pub unlocks: Vec<TokenUnlock>,
    pub pagination: TokenUnlocksPagination,
    #[serde(default)]
    pub meta: Option<serde_json::Value>,
}

/// Payload of a `token:lock` stream event — one frame per NEW Streamflow /
/// Jupiter Lock / Bonfida lock or vesting contract, emitted the moment the
/// account is first seen (~seconds after the create tx). Delivered on the
/// `token:locks` WebSocket channel (PRO+). Updates (claims / cancels /
/// closes) are NOT pushed — poll
/// [`Token::locks`](crate::api::token::Token::locks) for the live state.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenLockEvent {
    pub lock_account: String,
    pub program: LockProgram,
    pub mint: String,
    pub kind: LockKind,
    #[serde(default)]
    pub sender: Option<String>,
    #[serde(default)]
    pub recipient: Option<String>,
    /// Base units as a decimal STRING.
    pub amount_raw: String,
    /// May be `None` on the very first sighting of a mint.
    #[serde(default)]
    pub decimals: Option<i64>,
    #[serde(default)]
    pub start_at: Option<String>,
    #[serde(default)]
    pub cliff_at: Option<String>,
    #[serde(default)]
    pub end_at: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub tx_signature: Option<String>,
    #[serde(default)]
    pub slot: Option<i64>,
    #[serde(default)]
    pub created_at: Option<String>,
}

// ─── pump.fun creator-fee sharing (/tokens/{mint}/fee-shares, /tokens/fee-claims) — v0.26 ───

/// Where the `SharingConfig` in a [`TokenFeeSharesResponse`] came from:
/// `Stream` = our table (only NON-default splits are stored), `Chain` = a live
/// PDA read (so `is_default: true` — 100% to the creator — is a real answer).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FeeConfigSource {
    Stream,
    Chain,
    #[serde(other)]
    Other,
}

/// pump.fun fee-event type. `CreatorClaim` (the plain creator vault claim —
/// per creator, carries no mint) is excluded from the feed unless requested
/// via [`TokenFeeClaimsParams::event_type`].
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FeeEventType {
    SharesCreated,
    SharesUpdated,
    SharesReset,
    Distribution,
    SocialPdaCreated,
    SocialClaim,
    CreatorTransferred,
    CreatorClaim,
    #[serde(other)]
    Other,
}

impl FeeEventType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SharesCreated => "shares_created",
            Self::SharesUpdated => "shares_updated",
            Self::SharesReset => "shares_reset",
            Self::Distribution => "distribution",
            Self::SocialPdaCreated => "social_pda_created",
            Self::SocialClaim => "social_claim",
            Self::CreatorTransferred => "creator_transferred",
            Self::CreatorClaim => "creator_claim",
            Self::Other => "other",
        }
    }
}

/// Platform identity behind a `SocialFeePda` shareholder — fees earmarked
/// for e.g. an X account. `platform` 2 = X (`platform_label: "x"`); other
/// ids read `platform_<n>` until observed. `user_id` is the platform-native
/// numeric id, NOT the handle.
#[derive(Debug, Clone, Deserialize)]
pub struct FeeShareSocial {
    pub platform: i64,
    #[serde(default)]
    pub platform_label: Option<String>,
    pub user_id: String,
    /// Lifetime claimed by this identity, quote base units as a decimal STRING.
    #[serde(default)]
    pub lifetime_claimed_raw: Option<String>,
    #[serde(default)]
    pub lifetime_claimed: Option<f64>,
    #[serde(default)]
    pub lifetime_claimed_usd: Option<f64>,
    #[serde(default)]
    pub last_claimed_at: Option<String>,
}

/// One fee-share recipient — a current shareholder
/// ([`FeeSharingConfig::shareholders`]), a distribution recipient
/// ([`FeeDistributions::recipients`]) or a past recipient no longer in the
/// split ([`FeeDistributions::past_recipients`]; `share_bps` then `None`).
#[derive(Debug, Clone, Deserialize)]
pub struct FeeShareholder {
    pub address: String,
    #[serde(default)]
    pub share_bps: Option<i64>,
    #[serde(default)]
    pub share_pct: Option<f64>,
    /// The config admin (normally the coin creator).
    #[serde(default)]
    pub is_admin: bool,
    /// Address is a pump_fees `SocialFeePda` — fees earmarked for a platform
    /// identity ([`FeeShareholder::social`]).
    #[serde(default)]
    pub is_social_pda: bool,
    #[serde(default)]
    pub social: Option<FeeShareSocial>,
    /// Received via distributions since 2026-08-17, quote base units as a
    /// decimal STRING.
    #[serde(default)]
    pub received_raw: Option<String>,
    #[serde(default)]
    pub received: Option<f64>,
    #[serde(default)]
    pub received_usd: Option<f64>,
    #[serde(default)]
    pub payout_count: i64,
    #[serde(default)]
    pub last_payout_at: Option<String>,
}

/// The on-chain pump.fun `SharingConfig` of a coin (pump_fees PDA
/// `["sharing-config", mint]`).
#[derive(Debug, Clone, Deserialize)]
pub struct FeeSharingConfig {
    /// The SharingConfig PDA.
    pub sharing_config: String,
    #[serde(default)]
    pub admin: Option<String>,
    #[serde(default)]
    pub admin_revoked: Option<bool>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub version: Option<i64>,
    /// `Some(true)` = 100% to the admin — no redirect.
    #[serde(default)]
    pub is_default: Option<bool>,
    /// Share (bps) going to non-admin addresses.
    #[serde(default)]
    pub redirected_bps: i64,
    #[serde(default)]
    pub redirected_pct: f64,
    /// Share (bps) going to `SocialFeePda` addresses.
    #[serde(default)]
    pub social_bps: i64,
    #[serde(default)]
    pub social_pct: f64,
    #[serde(default)]
    pub shareholders: Vec<FeeShareholder>,
    pub source: FeeConfigSource,
    #[serde(default)]
    pub updated_at: Option<String>,
}

/// Quote asset the fee amounts are denominated in (SOL unless a
/// stable-quoted coin).
#[derive(Debug, Clone, Deserialize)]
pub struct FeeQuote {
    pub symbol: String,
    pub decimals: i64,
    #[serde(default)]
    pub sol_usd: Option<f64>,
}

/// Roll-up of every `distribute_creator_fees` payout on the mint since
/// 2026-08-17 (pro-rata per shareholder).
#[derive(Debug, Clone, Deserialize)]
pub struct FeeDistributions {
    pub count: i64,
    /// Quote base units as a decimal STRING.
    pub total_raw: String,
    #[serde(default)]
    pub total: Option<f64>,
    #[serde(default)]
    pub total_usd: Option<f64>,
    #[serde(default)]
    pub last_at: Option<String>,
    /// Current shareholders with what each has received.
    #[serde(default)]
    pub recipients: Vec<FeeShareholder>,
    /// Addresses that received payouts but are no longer in the split.
    #[serde(default)]
    pub past_recipients: Vec<FeeShareholder>,
    #[serde(default)]
    pub payouts_considered: i64,
    #[serde(default)]
    pub payouts_truncated: bool,
}

/// One recent `distribute_creator_fees` payout.
#[derive(Debug, Clone, Deserialize)]
pub struct FeeRecentDistribution {
    pub at: String,
    pub tx_signature: String,
    /// Quote base units as a decimal STRING.
    pub amount_raw: String,
    #[serde(default)]
    pub amount: Option<f64>,
    #[serde(default)]
    pub amount_usd: Option<f64>,
    /// Per-shareholder split of this payout (untyped — shape follows the
    /// decoded Anchor event).
    #[serde(default)]
    pub shareholders: Vec<serde_json::Value>,
    /// Transaction signer.
    #[serde(default)]
    pub actor: Option<String>,
}

/// `GET /tokens/{mint}/fee-shares` — pump.fun creator-fee sharing on a mint:
/// who receives what share of the creator fees, the distributions rollup and
/// the config change log. **Event history starts 2026-08-17.**
#[derive(Debug, Clone, Deserialize)]
pub struct TokenFeeSharesResponse {
    pub mint: String,
    /// `None` only when the live read failed on every RPC endpoint
    /// (`config_error` set).
    #[serde(default)]
    pub config: Option<FeeSharingConfig>,
    /// The SharingConfig PDA address.
    pub config_pda: String,
    #[serde(default)]
    pub config_error: Option<String>,
    pub quote: FeeQuote,
    pub distributions: FeeDistributions,
    /// Config changes + creator transfers, newest first (untyped rows).
    #[serde(default)]
    pub history: Vec<serde_json::Value>,
    #[serde(default)]
    pub recent_distributions: Vec<FeeRecentDistribution>,
    #[serde(default)]
    pub meta: Option<serde_json::Value>,
}

/// Platform identity on a `social_claim` / `social_pda_created` fee event.
#[derive(Debug, Clone, Deserialize)]
pub struct FeeClaimSocial {
    /// Raw platform id (2 = X).
    pub platform: i64,
    #[serde(default)]
    pub platform_label: Option<String>,
    /// Platform-native numeric user id, not the handle.
    pub user_id: String,
    /// The `SocialFeePda` address.
    #[serde(default)]
    pub pda: Option<String>,
}

/// A shareholder as recorded on a config-change event.
#[derive(Debug, Clone, Deserialize)]
pub struct FeeClaimShareholder {
    pub address: String,
    pub share_bps: i64,
}

/// `distribution` only: the pro-rata amount paid to one shareholder.
#[derive(Debug, Clone, Deserialize)]
pub struct FeeClaimPayout {
    pub address: String,
    pub share_bps: i64,
    /// Quote base units as a decimal STRING.
    pub amount_raw: String,
    #[serde(default)]
    pub amount: Option<f64>,
    #[serde(default)]
    pub amount_usd: Option<f64>,
}

/// One decoded pump.fun fee event on the feed.
#[derive(Debug, Clone, Deserialize)]
pub struct FeeClaimEvent {
    pub id: i64,
    #[serde(rename = "type")]
    pub event_type: FeeEventType,
    /// The event's own on-chain timestamp, ISO 8601.
    pub at: String,
    pub tx_signature: String,
    #[serde(default)]
    pub slot: Option<i64>,
    /// `None` for social claims and creator vault claims (per identity / per
    /// creator).
    #[serde(default)]
    pub mint: Option<String>,
    #[serde(default)]
    pub admin: Option<String>,
    /// Transaction signer.
    #[serde(default)]
    pub actor: Option<String>,
    /// Payout / claim recipient wallet, or the new creator.
    #[serde(default)]
    pub recipient: Option<String>,
    /// Quote base units as a decimal STRING (SOL lamports unless a
    /// stable-quoted coin).
    #[serde(default)]
    pub amount_raw: Option<String>,
    #[serde(default)]
    pub amount: Option<f64>,
    #[serde(default)]
    pub amount_usd: Option<f64>,
    /// Quote symbol (`"SOL"` …).
    #[serde(default)]
    pub quote: Option<String>,
    #[serde(default)]
    pub social: Option<FeeClaimSocial>,
    #[serde(default)]
    pub shareholders: Option<Vec<FeeClaimShareholder>>,
    /// `distribution` only: pro-rata amount per shareholder.
    #[serde(default)]
    pub payouts: Option<Vec<FeeClaimPayout>>,
    /// Full decoded Anchor event.
    #[serde(default)]
    pub payload: Option<serde_json::Value>,
}

/// Query params for [`Token::fee_claims`](crate::api::token::Token::fee_claims).
/// Unset fields are omitted from the query string.
#[derive(Debug, Clone, Default, Serialize)]
pub struct TokenFeeClaimsParams {
    /// Comma list of event types (`"distribution,social_claim"`); default is
    /// every type except `creator_claim`. Serialised as `type=`.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub event_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mint: Option<String>,
    /// Payout / claim recipient wallet, or new creator.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipient: Option<String>,
    /// Transaction signer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actor: Option<String>,
    /// Raw platform id (2 = X).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub social_platform: Option<i64>,
    /// Platform-native numeric user id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub social_user_id: Option<String>,
    /// Amount floor in SOL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_sol: Option<f64>,
    /// ISO 8601 cursor (`pagination.next_since`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// ISO 8601 — page back.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    /// 1–100; default 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// `GET /tokens/fee-claims` — pump.fun fee-event feed, newest first. Pushed
/// live as `token:fee_claim` on the `token:fee_claims` channel
/// ([`TokenFeeClaimEvent`]). **History starts 2026-08-17.**
#[derive(Debug, Clone, Deserialize)]
pub struct TokenFeeClaimsResponse {
    #[serde(default)]
    pub events: Vec<FeeClaimEvent>,
    pub pagination: TimeCursorPagination,
    #[serde(default)]
    pub stream: Option<StreamPointer>,
    #[serde(default)]
    pub meta: Option<serde_json::Value>,
}

/// Payload of a `token:fee_claim` stream event — one frame per stored
/// pump.fun fee event, emitted the moment the tx confirms. Delivered on the
/// `token:fee_claims` WebSocket channel (PRO+). NOTE: this is the writer's
/// raw row, not the enriched REST [`FeeClaimEvent`] — no `amount` /
/// `amount_usd`, and the social identity is flattened into
/// `social_platform` / `social_user_id` / `social_fee_pda`.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenFeeClaimEvent {
    pub id: i64,
    pub event_type: FeeEventType,
    pub tx_signature: String,
    #[serde(default)]
    pub slot: Option<i64>,
    /// The event's own on-chain timestamp, ISO 8601.
    pub block_time: String,
    /// `None` for social claims and creator vault claims.
    #[serde(default)]
    pub mint: Option<String>,
    #[serde(default)]
    pub sharing_config: Option<String>,
    #[serde(default)]
    pub admin: Option<String>,
    #[serde(default)]
    pub actor: Option<String>,
    #[serde(default)]
    pub recipient: Option<String>,
    /// Quote base units as a decimal STRING.
    #[serde(default)]
    pub amount_raw: Option<String>,
    #[serde(default)]
    pub quote_mint: Option<String>,
    #[serde(default)]
    pub social_platform: Option<i64>,
    #[serde(default)]
    pub social_user_id: Option<String>,
    #[serde(default)]
    pub social_fee_pda: Option<String>,
    #[serde(default)]
    pub shareholders: Option<serde_json::Value>,
}

// ─── Token surges & revivals (/tokens/surges, WS token:surges) — v0.27 ───

/// Kind of momentum fire. `Surge` = a token < 30 min old running hard vs its
/// launch MC; `Revival` = a token dormant ≥ 24 h that started trading again
/// (confirmed by real buys on the tape, never by a price mark). `Other`
/// catches kinds added after this crate shipped.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SurgeKind {
    Surge,
    Revival,
    #[serde(other)]
    Other,
}

impl SurgeKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Surge => "surge",
            Self::Revival => "revival",
            Self::Other => "other",
        }
    }
}

/// Surge tier — each fires at most once per mint; tiers are independent (a
/// token can go straight to `Breakout`). Revivals carry no tier (`None`).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SurgeTier {
    /// ≤ 10 min old, ≥ $12k, ≥ 3× launch MC.
    Early,
    /// ≤ 30 min old, ≥ $30k, ≥ 6× launch MC AND ≥ 2× the lowest sample of
    /// the last 3 min — it is climbing now.
    Strong,
    /// ≤ 2 min old, ≥ $45k, ≥ 8× launch MC.
    Breakout,
    #[serde(other)]
    Other,
}

impl SurgeTier {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Early => "early",
            Self::Strong => "strong",
            Self::Breakout => "breakout",
            Self::Other => "other",
        }
    }
}

/// How the token's birth was established: `Sniper` = pre-confirm pump.fun
/// deploy (deshred), `Deployer` = confirmed on-chain create, `FirstSeen` =
/// the first trade the firehose observed (credible as a launch only on a
/// launchpad curve).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SurgeBirthSource {
    Sniper,
    Deployer,
    FirstSeen,
    #[serde(other)]
    Other,
}

/// `Launch` = the baseline is the first MC sample after birth (≤ 90 s);
/// `Late` = the engine first saw the token later (restart mid-life) — the
/// launch multiple is then NOT applied, USD floor + velocity only.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SurgeBaselineSource {
    Launch,
    Late,
    #[serde(other)]
    Other,
}

/// What the burst tape was measured on: 1-minute `Candles` (every DEX we
/// price) or live `WalletTrades` rows (pump-pipeline mints — used while the
/// open minute candle has not landed yet).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SurgeTapeSource {
    Candles,
    WalletTrades,
    #[serde(other)]
    Other,
}

/// Deployer reputation tier as carried on a fire (`Unranked` = no score yet).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SurgeDeployerTier {
    Elite,
    Good,
    Moderate,
    Rising,
    Cold,
    Unranked,
    #[serde(other)]
    Other,
}

impl SurgeDeployerTier {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Elite => "elite",
            Self::Good => "good",
            Self::Moderate => "moderate",
            Self::Rising => "rising",
            Self::Cold => "cold",
            Self::Unranked => "unranked",
            Self::Other => "other",
        }
    }
}

/// Risk flag a fire can carry — the honest half. Thresholds are echoed in
/// `definitions.risk_flags` on the response. `Other` catches flags added
/// after this crate shipped.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SurgeRiskFlag {
    /// ≥ 3 of the first-20 early buyers bought in the same block (surge only).
    BundledLaunch,
    /// < 8 unique buyers where wallet data exists, else < 10 buys on the tape.
    FewBuyers,
    /// ≥ 4 trades per wallet across < 15 wallets.
    WashPattern,
    /// Liquidity < $3k or liquidity / MC < 3%.
    ThinLiquidity,
    /// Deployer tier = cold.
    ColdDeployer,
    /// ≥ 3 early buyers are known sniper wallets.
    SniperHeavy,
    /// ≥ 50% of a ≥ 5-wallet early cohort has sold.
    EarlyBuyersExiting,
    /// More sells than buys on the tape at fire time.
    SellPressure,
    /// The price moved but no tape covering the window holds a parsed swap —
    /// real but unmeasured.
    NoTapeTrades,
    /// Revival with no pre-dormancy MC to compare against.
    NoPriorPrice,
    /// Mint authority not revoked.
    MintAuthorityActive,
    /// Token-2022 transfer fee > 0.
    TransferFee,
    #[serde(other)]
    Other,
}

impl SurgeRiskFlag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::BundledLaunch => "bundled_launch",
            Self::FewBuyers => "few_buyers",
            Self::WashPattern => "wash_pattern",
            Self::ThinLiquidity => "thin_liquidity",
            Self::ColdDeployer => "cold_deployer",
            Self::SniperHeavy => "sniper_heavy",
            Self::EarlyBuyersExiting => "early_buyers_exiting",
            Self::SellPressure => "sell_pressure",
            Self::NoTapeTrades => "no_tape_trades",
            Self::NoPriorPrice => "no_prior_price",
            Self::MintAuthorityActive => "mint_authority_active",
            Self::TransferFee => "transfer_fee",
            Self::Other => "other",
        }
    }
}

/// The burst tape — trades since birth (surge) or since the revival minute.
/// `available: false` = no tape covers the window yet (candle lag; every
/// count is `None`). `unique_buyers` / `unique_wallets` /
/// `trades_per_wallet` are `None` when the mint is outside wallet-trade
/// coverage (`wallet_data_available: false`) — never inferred.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SurgeTape {
    /// ISO 8601 start of the window.
    #[serde(default)]
    pub since: Option<String>,
    #[serde(default)]
    pub available: bool,
    #[serde(default)]
    pub source: Option<SurgeTapeSource>,
    #[serde(default)]
    pub buys: Option<i64>,
    #[serde(default)]
    pub sells: Option<i64>,
    #[serde(default)]
    pub trades: Option<i64>,
    #[serde(default)]
    pub buy_volume_usd: Option<f64>,
    #[serde(default)]
    pub sell_volume_usd: Option<f64>,
    #[serde(default)]
    pub volume_usd: Option<f64>,
    #[serde(default)]
    pub mev_volume_usd: Option<f64>,
    #[serde(default)]
    pub buy_sol: Option<f64>,
    #[serde(default)]
    pub sell_sol: Option<f64>,
    #[serde(default)]
    pub unique_buyers: Option<i64>,
    #[serde(default)]
    pub unique_wallets: Option<i64>,
    #[serde(default)]
    pub trades_per_wallet: Option<f64>,
    #[serde(default)]
    pub wallet_data_available: bool,
}

/// Tracked-KOL involvement on the tape (at most 10 `names`).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SurgeKol {
    #[serde(default)]
    pub buyers: i64,
    #[serde(default)]
    pub buys: i64,
    #[serde(default)]
    pub sells: i64,
    #[serde(default)]
    pub names: Vec<String>,
}

/// The first-20 early-buyer cohort at fire time.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SurgeEarlyBuyers {
    #[serde(default)]
    pub count: i64,
    /// Bought in the same block as ≥ 2 other early buyers.
    #[serde(default)]
    pub bundled: i64,
    #[serde(default)]
    pub cohort_sol: Option<f64>,
    /// Cohort wallets that have already sold.
    #[serde(default)]
    pub sold: i64,
    /// Early buyers that are known sniper wallets.
    #[serde(default)]
    pub sniper_wallets: i64,
}

/// Deployer reputation as carried on a fire ([`TokenSurgeEvent::deployer`]
/// is `None` when the deployer is unknown).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SurgeDeployer {
    #[serde(default)]
    pub wallet: Option<String>,
    #[serde(default)]
    pub tier: Option<SurgeDeployerTier>,
    #[serde(default)]
    pub bonding_rate: Option<f64>,
    #[serde(default)]
    pub total_bonded: Option<i64>,
    #[serde(default)]
    pub total_deployed: Option<i64>,
    #[serde(default)]
    pub runner_rate: Option<f64>,
    #[serde(default)]
    pub labeled_tokens: Option<i64>,
    /// Last-10 outcome string, e.g. `"BDDBBDDDBD"` (B = bonded, D = dead).
    #[serde(default)]
    pub recent: Option<String>,
}

/// +1 h outcome, present on REST rows ≥ 65 min old (computed from candles
/// every 10 min). `priced_after_1h: false` = no candle in the hour — the
/// token stopped being priced, NOT zero. Never on the WebSocket event.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SurgeOutcome {
    #[serde(default)]
    pub computed_at: Option<String>,
    #[serde(default)]
    pub mc_usd_1h_after: Option<f64>,
    #[serde(default)]
    pub peak_mc_usd_1h_after: Option<f64>,
    #[serde(default)]
    pub low_mc_usd_1h_after: Option<f64>,
    /// `mc_usd_1h_after ÷ market_cap_usd` at the fire.
    #[serde(default)]
    pub mc_1h_multiple: Option<f64>,
    /// `peak_mc_usd_1h_after ÷ market_cap_usd` at the fire.
    #[serde(default)]
    pub peak_1h_multiple: Option<f64>,
    #[serde(default)]
    pub priced_after_1h: bool,
}

/// One momentum fire — a row of [`TokenSurgesResponse::events`] and, minus
/// `outcome`, the payload of a `token:surge` / `token:revival` stream event
/// (see [`TokenSurgeStreamEvent`]). Both kinds share one shape: `tier` is
/// `None` on revivals; `dormant_hours` / `prev_mc_usd` /
/// `mc_vs_prev_multiple` are `None` on surges; `baseline_*` / `mc_multiple`
/// / `mc_change_3m_pct` are `None` on revivals. Nearly every scalar is an
/// `Option` — `None` means unknown, never zero.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenSurgeEvent {
    /// Row id. Always set on REST rows; may be `None` on a stream frame.
    #[serde(default)]
    pub id: Option<i64>,
    pub kind: SurgeKind,
    #[serde(default)]
    pub tier: Option<SurgeTier>,
    pub mint: String,
    #[serde(default)]
    pub symbol: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    /// Venue at birth / classification (what the first_seen rule was judged on).
    #[serde(default)]
    pub launchpad: Option<String>,
    /// Where it trades at fire time — a pump token that graduated is
    /// `pumpfun` / `pumpswap`.
    #[serde(default)]
    pub primary_dex: Option<String>,
    /// ISO 8601.
    pub fired_at: String,
    #[serde(default)]
    pub birth_at: Option<String>,
    #[serde(default)]
    pub birth_source: Option<SurgeBirthSource>,
    #[serde(default)]
    pub age_seconds: Option<i64>,
    #[serde(default)]
    pub market_cap_usd: Option<f64>,
    #[serde(default)]
    pub liquidity_usd: Option<f64>,
    #[serde(default)]
    pub liquidity_to_mc_ratio: Option<f64>,
    #[serde(default)]
    pub price_usd: Option<f64>,
    /// Surge only: launch MC (`baseline_source: Launch`).
    #[serde(default)]
    pub baseline_mc_usd: Option<f64>,
    #[serde(default)]
    pub baseline_source: Option<SurgeBaselineSource>,
    /// Surge only: `market_cap_usd ÷ baseline_mc_usd`; `None` when the
    /// baseline is `Late`.
    #[serde(default)]
    pub mc_multiple: Option<f64>,
    /// Surge only: climb vs the lowest sample of the last 3 min, in percent.
    #[serde(default)]
    pub mc_change_3m_pct: Option<f64>,
    /// Revival only.
    #[serde(default)]
    pub dormant_hours: Option<f64>,
    /// Revival only: pre-dormancy candle close MC.
    #[serde(default)]
    pub prev_mc_usd: Option<f64>,
    /// Revival only: `market_cap_usd ÷ prev_mc_usd`.
    #[serde(default)]
    pub mc_vs_prev_multiple: Option<f64>,
    #[serde(default)]
    pub peak_mc_usd: Option<f64>,
    #[serde(default)]
    pub pct_of_peak: Option<f64>,
    #[serde(default)]
    pub bonding_progress_pct: Option<f64>,
    #[serde(default)]
    pub is_bonded: Option<bool>,
    #[serde(default)]
    pub tape: SurgeTape,
    #[serde(default)]
    pub kol: SurgeKol,
    #[serde(default)]
    pub early_buyers: SurgeEarlyBuyers,
    /// `None` when the deployer is unknown.
    #[serde(default)]
    pub deployer: Option<SurgeDeployer>,
    /// Flat copies of `deployer.wallet` / `deployer.tier` (what the
    /// subscribe filter reads).
    #[serde(default)]
    pub deployer_wallet: Option<String>,
    #[serde(default)]
    pub deployer_tier: Option<SurgeDeployerTier>,
    #[serde(default)]
    pub mint_authority_revoked: Option<bool>,
    #[serde(default)]
    pub freeze_authority_revoked: Option<bool>,
    #[serde(default)]
    pub is_token_2022: Option<bool>,
    /// Unknown flags (added after this crate shipped) deserialize as
    /// [`SurgeRiskFlag::Other`].
    #[serde(default)]
    pub risk_flags: Vec<SurgeRiskFlag>,
    #[serde(default)]
    pub detail_url: Option<String>,
    /// `Some(false)` when the one-round-trip enrichment failed (tape / kol /
    /// early_buyers then carry zeros / `None`s).
    #[serde(default)]
    pub enrichment_available: Option<bool>,
    /// REST only — `None` until the fire is ≥ 65 min old.
    #[serde(default)]
    pub outcome: Option<SurgeOutcome>,
}

/// Payload of a `token:surge` / `token:revival` stream event (channel
/// `token:surges`, PRO+) — pushed by the surge-tracker the moment a fire is
/// confirmed. The same shape as the REST row; `outcome` is always `None`
/// on the stream (poll [`Token::surges`](crate::api::token::Token::surges)
/// for it once the fire is ≥ 65 min old).
pub type TokenSurgeStreamEvent = TokenSurgeEvent;

/// Query params for [`Token::surges`](crate::api::token::Token::surges).
/// Unset fields are omitted from the query string.
#[derive(Debug, Clone, Default, Serialize)]
pub struct TokenSurgesParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<SurgeKind>,
    /// Surge only — the API answers 400 with `kind: Revival`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier: Option<SurgeTier>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mint: Option<String>,
    /// ISO 8601 — only fires after this instant (use `pagination.next_since`
    /// to poll forward).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// ISO 8601 — page back: only fires before this instant (use
    /// `pagination.next_before`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_mc_usd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_mc_usd: Option<f64>,
    /// Buys on the tape at fire time ≥.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_buys: Option<u32>,
    /// Launchpad at birth, e.g. `"pumpfun"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub launchpad: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deployer_tier: Option<SurgeDeployerTier>,
    /// Comma list of [`SurgeRiskFlag`] names (`"bundled_launch,sniper_heavy"`)
    /// — rows carrying ANY of them are dropped; an unknown flag is a 400
    /// with `known_flags[]`. Build it with [`SurgeRiskFlag::as_str`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_flags: Option<String>,
    /// Only rows with no risk flags at all.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only_clean: Option<bool>,
    /// Also return per-(kind, tier) hit-rates ([`SurgeStats`]) over `days`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stats: Option<bool>,
    /// Stats window, 1–30; default 7.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days: Option<u32>,
    /// 1–200; default 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// One per-(kind, tier) hit-rate row of [`SurgeStats`]. Only fires ≥ 65 min
/// old with a computed outcome count (`with_outcome`). Out-of-sample by
/// construction — the fire is recorded before the outcome exists.
#[derive(Debug, Clone, Deserialize)]
pub struct SurgeStatsRow {
    pub kind: SurgeKind,
    #[serde(default)]
    pub tier: Option<SurgeTier>,
    #[serde(default)]
    pub fires: i64,
    #[serde(default)]
    pub with_outcome: i64,
    /// MC one hour after the fire ≥ MC at the fire.
    #[serde(default)]
    pub up_1h: i64,
    #[serde(default)]
    pub up_1h_pct: Option<f64>,
    #[serde(default)]
    pub median_peak_multiple: Option<f64>,
    #[serde(default)]
    pub p75_peak_multiple: Option<f64>,
    #[serde(default)]
    pub median_mc_1h_multiple: Option<f64>,
    #[serde(default)]
    pub doubled_1h: i64,
    #[serde(default)]
    pub doubled_1h_pct: Option<f64>,
}

/// Per-(kind, tier) hit-rates returned with `stats: Some(true)`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SurgeStats {
    #[serde(default)]
    pub days: i64,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub rows: Vec<SurgeStatsRow>,
}

/// Echo of the filters a [`TokenSurgesResponse`] was served with.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SurgeFilters {
    #[serde(default)]
    pub kind: Option<SurgeKind>,
    #[serde(default)]
    pub tier: Option<SurgeTier>,
    #[serde(default)]
    pub mint: Option<String>,
    #[serde(default)]
    pub launchpad: Option<String>,
    #[serde(default)]
    pub deployer_tier: Option<SurgeDeployerTier>,
    #[serde(default)]
    pub min_mc_usd: Option<f64>,
    #[serde(default)]
    pub max_mc_usd: Option<f64>,
    #[serde(default)]
    pub min_buys: Option<i64>,
    #[serde(default)]
    pub exclude_flags: Vec<String>,
    #[serde(default)]
    pub only_clean: bool,
}

/// `GET /tokens/surges` — token momentum fires (surges + revivals), newest
/// first, each with the burst tape, KOL involvement, early-buyer cohort,
/// deployer reputation, `risk_flags` and (≥ 65 min old) the +1 h `outcome`.
/// Pushed live as `token:surge` / `token:revival` on the `token:surges`
/// channel ([`TokenSurgeStreamEvent`]).
#[derive(Debug, Clone, Deserialize)]
pub struct TokenSurgesResponse {
    #[serde(default)]
    pub events: Vec<TokenSurgeEvent>,
    pub pagination: TimeCursorPagination,
    #[serde(default)]
    pub filters: Option<SurgeFilters>,
    /// Only with `stats: Some(true)`.
    #[serde(default)]
    pub stats: Option<SurgeStats>,
    #[serde(default)]
    pub stream: Option<StreamPointer>,
    /// The live rule thresholds the response was produced under (`surge` /
    /// `revival` / `shared` / `risk_flags` / `tiers`), read straight from the
    /// engine — untyped, the block is documentation that cannot drift.
    #[serde(default)]
    pub definitions: Option<serde_json::Value>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub meta: Option<serde_json::Value>,
}

/// Server-side subscribe filters for the `token:surges` WebSocket channel —
/// serialise it as the `filters` object of the subscribe frame. `tiers`
/// applies to surges only (revivals always pass it); `exclude_flags` drops a
/// fire carrying ANY listed flag. Unset fields are omitted.
#[derive(Debug, Clone, Default, Serialize)]
pub struct SurgeSubscribeFilters {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kinds: Option<Vec<SurgeKind>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tiers: Option<Vec<SurgeTier>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub launchpads: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_flags: Option<Vec<SurgeRiskFlag>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_mc_usd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_mc_usd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deployer_tier: Option<Vec<SurgeDeployerTier>>,
}

// ─── Token OHLC candles (/tokens/{mint}/candles) ────────────────────────────

/// Query params for [`Token::candles`](crate::api::token::Token::candles).
/// Unset fields are omitted from the query string.
#[derive(Debug, Clone, Default, Serialize)]
pub struct CandlesParams {
    /// Timeframe / bucket size (e.g. "1m"). Defaults server-side when unset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tf: Option<String>,
    /// Max number of candles to return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Lower bound of the time window (ISO 8601).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Upper bound of the time window (ISO 8601).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

/// A single OHLC candle. Each nullable field is `None` when the underlying data
/// was unavailable, and the ULTRA-only fields are absent for lower tiers.
#[derive(Debug, Clone, Deserialize)]
pub struct Candle {
    /// Bucket start time (ISO 8601).
    pub t: String,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    /// Total USD volume traded in the bucket.
    pub volume_usd: f64,
    /// Number of trades in the bucket.
    pub trades: i64,
    #[serde(default)]
    pub market_cap_usd: Option<f64>,
    /// ULTRA — buy-side USD volume.
    #[serde(default)]
    pub buy_volume_usd: Option<f64>,
    /// ULTRA — sell-side USD volume.
    #[serde(default)]
    pub sell_volume_usd: Option<f64>,
    /// ULTRA — net USD flow (buy minus sell).
    #[serde(default)]
    pub net_volume_usd: Option<f64>,
    /// ULTRA — liquidity USD at bucket open.
    #[serde(default)]
    pub open_liquidity_usd: Option<f64>,
    /// ULTRA — liquidity USD at bucket close.
    #[serde(default)]
    pub close_liquidity_usd: Option<f64>,
    /// ULTRA — highest market cap USD in the bucket.
    #[serde(default)]
    pub high_mc_usd: Option<f64>,
    /// ULTRA — lowest market cap USD in the bucket.
    #[serde(default)]
    pub low_mc_usd: Option<f64>,
    /// ULTRA — buy trade count.
    #[serde(default)]
    pub buy_count: Option<i64>,
    /// ULTRA — sell trade count.
    #[serde(default)]
    pub sell_count: Option<i64>,
    /// ULTRA — MEV-attributed USD volume.
    #[serde(default)]
    pub volume_mev_usd: Option<f64>,
}

/// 1-minute OHLC candle series for a token (PRO/ULTRA).
#[derive(Debug, Clone, Deserialize)]
pub struct CandlesResponse {
    pub mint: String,
    /// Timeframe of each candle (e.g. "1m").
    pub timeframe: String,
    /// Lower bound of the returned window (ISO 8601).
    pub from: String,
    /// Upper bound of the returned window (ISO 8601).
    pub to: String,
    pub count: i64,
    /// Whether ULTRA net-flow fields are populated on the candles.
    pub net_flow_included: bool,
    pub candles: Vec<Candle>,
    #[serde(default)]
    pub truncated: Option<bool>,
    /// Oldest instant this page covers.
    #[serde(default)]
    pub covered_from: Option<String>,
    /// Plan history floor (PRO 30 d); null = no floor.
    #[serde(default)]
    pub history_floor: Option<String>,
    #[serde(default)]
    pub history_clamped: Option<bool>,
    /// true = the whole window is older than the plan floor (empty page, not an error).
    #[serde(default)]
    pub history_outside_plan: Option<bool>,
    /// `none`: missing buckets are absent, never synthesized.
    #[serde(default)]
    pub gap_fill: Option<String>,
    /// Candles at or after it are still open.
    #[serde(default)]
    pub open_bucket_start: Option<String>,
    /// false = per-candle quality lookup failed (None quality = not checked).
    #[serde(default)]
    pub quality_checked: Option<bool>,
}

// ─── Token flow (/tokens/{mint}/flow) ───────────────────────────────────────

/// Query params for [`Token::token_flow`](crate::api::token::Token::token_flow).
/// Unset fields are omitted from the query string.
#[derive(Debug, Clone, Default, Serialize)]
pub struct TokenFlowParams {
    /// Lookback window — `"1h"` (default) or `"24h"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<String>,
}

/// Aggregated buy/sell flow for a token over a 1h or 24h window (PRO+).
#[derive(Debug, Clone, Deserialize)]
pub struct TokenFlowResponse {
    pub mint: String,
    /// Window the figures cover — `"1h"` or `"24h"`.
    pub window: String,
    /// Window start time (ISO 8601).
    pub from: String,
    pub unique_wallets: f64,
    pub unique_buyers: f64,
    pub unique_sellers: f64,
    pub buy_count: f64,
    pub sell_count: f64,
    pub total_trades: f64,
    pub buy_sol: f64,
    pub sell_sol: f64,
    /// Net SOL flow — `buy_sol` minus `sell_sol`.
    pub net_sol: f64,
    pub trades_per_wallet: f64,
    /// v0.23.4 — trade-coverage disclosure; when `in_scope` is `false` the
    /// zero counts mean "not covered", not "no activity".
    #[serde(default)]
    pub coverage: Option<TokenTradesCoverage>,
}

// ─── Token trade tape (/tokens/{mint}/trades, v0.22) ────────────────────────

/// Query params for [`Token::trades`](crate::api::token::Token::trades).
/// Unset fields are omitted from the query string.
#[derive(Debug, Clone, Default, Serialize)]
pub struct TokenTradesParams {
    /// `block_time` (default) | `committed` (storage order, resumable with `next_committed_cursor`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<String>,
    /// `order=committed` only: `next_committed_cursor` of the previous page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub committed_cursor: Option<String>,
    /// `order=committed` only: Unix milliseconds start (default now - 1 h).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub committed_since: Option<i64>,
    /// `order=committed` only: 60-172800 s (default 86400).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lookback_s: Option<u32>,
    /// 1–500; default 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// From `next_cursor` of a previous response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<WalletTradeAction>,
    /// Filter to a single wallet address (base58).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet: Option<String>,
    /// Unix epoch seconds; default FULL history (capture starts 2026-04-12).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<i64>,
    /// Unix epoch seconds; default now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub until: Option<i64>,
}

/// One raw trade on a token's tape.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenTrade {
    pub tx_signature: String,
    pub wallet_address: String,
    /// `"buy"` | `"sell"`.
    pub action: String,
    pub sol_amount: f64,
    pub token_amount: f64,
    /// THIS TRADE's executed price: `sol_amount / token_amount`, so it reconciles
    /// exactly with the amounts on the same row and with the PnL endpoints.
    /// `sol_amount` is the wallet's net SOL movement, so this is the trader's
    /// all-in effective rate — swap fee and any account rent included, not the
    /// pool mid. `None` for dust and zero-SOL legs.
    ///
    /// Changed 2026-08-16: previously the canonical pool price, which disagreed
    /// with the row's own amounts by a 7.9% median. That value moved to
    /// [`TokenTrade::market_price_sol`].
    #[serde(default)]
    pub price_sol: Option<f64>,
    /// [`TokenTrade::price_sol`] in USD.
    #[serde(default)]
    pub price_usd: Option<f64>,
    /// Canonical pool price sampled near this trade's slot — one value per token
    /// per update, so every trade in the same slot shares it. Use for a per-token
    /// series; use `price_sol` for cost basis and PnL.
    #[serde(default)]
    pub market_price_sol: Option<f64>,
    /// [`TokenTrade::market_price_sol`] in USD.
    #[serde(default)]
    pub market_price_usd: Option<f64>,
    #[serde(default)]
    pub early_buyer_rank: Option<i64>,
    #[serde(default)]
    pub slot: Option<i64>,
    /// Unix epoch seconds.
    pub block_time: i64,
    /// ISO 8601 — `block_time` rendered as a timestamp.
    pub traded_at: String,
    /// `order=committed` only: insert time.
    #[serde(default)]
    pub committed_at: Option<String>,
    /// `order=committed` only: committed_at - block_time.
    #[serde(default)]
    pub late_by_ms: Option<i64>,
    /// `order=committed` only: late_by_ms > 60000.
    #[serde(default)]
    pub late: Option<bool>,
    #[serde(default)]
    pub market_price_observed_at: Option<String>,
    /// `observed` | `not_recorded` | `not_applicable`.
    #[serde(default)]
    pub market_price_observed_at_status: Option<String>,
    /// `mc_tracker`.
    #[serde(default)]
    pub market_price_source: Option<String>,
    /// `last_measured_market_price` = NOT the price at this trade.
    #[serde(default)]
    pub market_price_semantics: Option<String>,
}

/// Echo of the filters a token-trades page was produced with.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenTradesFilters {
    #[serde(default)]
    pub action: Option<String>,
    #[serde(default)]
    pub wallet: Option<String>,
    pub since: i64,
    pub until: i64,
}

/// Coverage honesty block: where the tape starts and what pipeline feeds it.
///
/// v0.23.4 — also returned (as an optional `coverage` field) on bundle, risk,
/// flow, cap-table, buyer-quality and the wallet
/// stats/pnl/positions/holdings/trades endpoints, with the new `in_scope`
/// probe.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenTradesCoverage {
    /// Unix epoch seconds — capture starts 2026-04-12.
    pub history_start: i64,
    /// e.g. `"pump.fun pipeline"` — trades outside that pipeline aren't on the tape.
    pub scope: String,
    /// v0.23.4 — `Some(true)` = persisted trades exist for this mint/wallet ·
    /// `Some(false)` = the subject sits outside the launchpad write-gate (read
    /// zeros as "not covered", NOT "no activity") · `None` = probe unavailable
    /// or an older cached response.
    #[serde(default)]
    pub in_scope: Option<bool>,
    /// Present when `in_scope` is `false`/`null` (and always on `/risk`) —
    /// human-readable explanation of what the coverage gap means.
    #[serde(default)]
    pub note: Option<String>,
    /// Same value as `in_scope`: persisted rows exist (presence, not completeness).
    #[serde(default)]
    pub data_observed: Option<bool>,
    /// Does the CURRENT capture gate admit this mint? (`"eligible"`,
    /// `"lapsed"`, `"excluded"`, `"unknown"`, `"admitted_previously"`,
    /// `"not_applicable"`; treat unknown values as `"unknown"`.)
    #[serde(default)]
    pub eligibility: Option<String>,
    #[serde(default)]
    pub eligibility_basis: Option<String>,
    /// Always `"not_verified"`: rows existing never proves a complete interval.
    #[serde(default)]
    pub completeness: Option<String>,
    /// Persistence size floor of the stored trade tape (server 2026-09-30).
    #[serde(default)]
    pub size_floor: Option<TradeSizeFloor>,
}

/// The stored trade tape drops buys under `min_sol` SOL (under
/// `min_stable_usd` when paid in USDC/USDT); sells that RECEIVE SOL are kept
/// at any size. Live streams, prices, market caps and candles are not subject
/// to it.
#[derive(Debug, Clone, Deserialize)]
pub struct TradeSizeFloor {
    pub min_sol: f64,
    pub min_stable_usd: f64,
    pub applies_to: String,
}

/// Preferred name for the coverage honesty block — it is no longer
/// trades-specific (see [`TokenTradesCoverage`]).
pub type TradeCoverage = TokenTradesCoverage;

/// Response of [`Token::trades`](crate::api::token::Token::trades).
#[derive(Debug, Clone, Deserialize)]
pub struct TokenTradesResponse {
    pub mint: String,
    pub trades: Vec<TokenTrade>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
    pub filters: TokenTradesFilters,
    pub coverage: TokenTradesCoverage,
    #[serde(default)]
    pub data_contract: Option<DataContract>,
    /// `order=committed` only.
    #[serde(default)]
    pub committed: Option<TokenTradesCommitted>,
    /// `order=committed` only; pass back as `committed_cursor`.
    #[serde(default)]
    pub next_committed_cursor: Option<String>,
}

// ─── Token depth / price impact (/tokens/{mint}/depth, v0.23) ───────────────

/// Query params for [`Token::depth`](crate::api::token::Token::depth).
/// Unset fields are omitted from the query string.
#[derive(Debug, Clone, Default, Serialize)]
pub struct DepthParams {
    /// CSV of SOL buy sizes — max 8 values, each `> 0` and `<= 10000`,
    /// e.g. `"0.5,1,5,10"`. Server default when unset: `0.5,1,5,10`.
    /// Prefer [`DepthParams::from_sizes`] to build this from numbers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sizes: Option<String>,
}

impl DepthParams {
    /// Build params from numeric SOL buy sizes — joined into the CSV the API
    /// expects (`?sizes=0.5,1,5,10`).
    pub fn from_sizes(sizes: &[f64]) -> Self {
        Self {
            sizes: Some(
                sizes
                    .iter()
                    .map(|s| s.to_string())
                    .collect::<Vec<_>>()
                    .join(","),
            ),
        }
    }
}

/// Slippage quote for one requested buy size against one pool.
#[derive(Debug, Clone, Deserialize)]
pub struct DepthQuote {
    /// Unquotable concentrated windows carry null numeric values.
    pub status: Option<String>,
    /// The requested buy size, in SOL.
    pub size_sol: f64,
    /// Tokens received for that buy (UI units).
    pub tokens_out: Option<f64>,
    /// Average execution price paid, SOL per token.
    pub avg_price_sol: Option<f64>,
    /// Price impact vs spot, percent (rounded to 2 decimals server-side).
    pub price_impact_pct: Option<f64>,
}

/// SOL required to move a pool's spot price up by 1% / 5% / 10%
/// (closed-form constant-product, fee-adjusted).
#[derive(Debug, Clone, Deserialize)]
pub struct DepthToMovePrice {
    #[serde(rename = "1pct")]
    pub pct_1: Option<f64>,
    #[serde(rename = "5pct")]
    pub pct_5: Option<f64>,
    #[serde(rename = "10pct")]
    pub pct_10: Option<f64>,
}

/// Per-pool depth breakdown: spot price, slippage quotes per buy size, and
/// how much SOL it takes to move the price 1/5/10%.
#[derive(Debug, Clone, Deserialize)]
pub struct DepthPool {
    pub model_detail: Option<String>,
    pub pool_account: Option<String>,
    pub fee_basis: Option<String>,
    pub bins_window: Option<DepthBinsWindow>,
    pub ticks_window: Option<DepthTicksWindow>,
    pub pool_address: String,
    pub dex: String,
    pub quote_mint: String,
    /// Pool model the depth was computed under — `"constant_product"` or `"curve"`.
    pub pool_model: String,
    /// Pool liquidity in USD (rounded). `None` when unknown.
    #[serde(default)]
    pub liquidity_usd: Option<f64>,
    /// `true` when the pool saw a swap within the last hour.
    pub is_active: bool,
    /// Always `true` on entries in `pools` (unsupported pools are split into
    /// `unsupported_pools` instead).
    pub depth_available: bool,
    /// Same as `pool_model` — the model the math used.
    pub model: String,
    /// Swap fee applied, percent (e.g. `0.25`).
    pub fee_pct: f64,
    /// `"stream"` (DB reserves from the firehose) or `"live_rpc"` (curve
    /// virtual reserves read live on-chain).
    pub source: String,
    /// Age of the reserves snapshot in milliseconds. `0` for `live_rpc`.
    pub reserves_age_ms: i64,
    /// Current spot price, SOL per token.
    pub spot_price_sol: f64,
    /// One slippage quote per requested size, in `sizes_sol` order.
    pub quotes: Vec<DepthQuote>,
    pub to_move_price: DepthToMovePrice,
}

/// A pool depth could not be computed for, with the machine-readable `reason`
/// (e.g. `"concentrated_liquidity_depth_not_supported"`, `"pool_model_unknown"`,
/// `"curve_graduated_use_amm_pool"`, `"reserves_unavailable"`).
#[derive(Debug, Clone, Deserialize)]
pub struct DepthUnsupportedPool {
    pub pool_address: String,
    pub dex: String,
    pub quote_mint: String,
    /// `None` when the pool hasn't been classified yet (`reason = "pool_model_unknown"`).
    #[serde(default)]
    pub pool_model: Option<String>,
    /// Pool liquidity in USD (rounded). `None` when unknown.
    #[serde(default)]
    pub liquidity_usd: Option<f64>,
    /// `true` when the pool saw a swap within the last hour.
    pub is_active: bool,
    /// v0.34 — with reason `dlmm_insufficient_liquidity_in_loaded_bins`: the
    /// largest SOL input (incl. fees) the loaded bins can absorb (0 = none).
    #[serde(default)]
    pub fillable_up_to_sol: Option<f64>,
    /// Why depth isn't available for this pool.
    pub reason: String,
}

/// Response of [`Token::depth`](crate::api::token::Token::depth).
///
/// When the mint has no tracked pools at all, `found` is `false`, `pools` and
/// `unsupported_pools` are empty, and `sol_usd` / `primary_pool` / `note` are
/// absent (`None`).
#[derive(Debug, Clone, Deserialize)]
pub struct TokenDepthResponse {
    pub pool_selection: Option<DepthPoolSelection>,
    pub mint: String,
    /// `true` when at least one pool has computable depth.
    pub found: bool,
    /// SOL/USD price used to convert stable-quoted pools. `None` when
    /// unavailable (or when the mint has no pools).
    #[serde(default)]
    pub sol_usd: Option<f64>,
    /// The SOL buy sizes the quotes were computed for (deduped, ascending).
    pub sizes_sol: Vec<f64>,
    /// Address of the deepest pool with depth available. `None` when no pool
    /// qualified (or when the mint has no pools).
    #[serde(default)]
    pub primary_pool: Option<String>,
    pub pools: Vec<DepthPool>,
    pub unsupported_pools: Vec<DepthUnsupportedPool>,
    /// Methodology caveat string. Absent when the mint has no pools.
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

// ─── Signal Scorecard (/signals) ────────────────────────────────────────────

/// Query params for [`Signals::performance`](crate::api::signals::Signals::performance).
/// Unset fields are omitted from the query string.
#[derive(Debug, Clone, Default, Serialize)]
pub struct SignalPerformanceParams {
    /// When `Some(true)`, append the per-day snapshot series (`history`) for
    /// drift inspection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub history: Option<bool>,
}

/// A single per-bucket reliability row within a signal's scorecard.
#[derive(Debug, Clone, Deserialize)]
pub struct SignalBucket {
    /// Bucket label (e.g. a value or threshold band for the signal).
    pub bucket: String,
    /// Out-of-sample hit rate for this bucket (0–1).
    #[serde(default)]
    pub hit_rate: Option<f64>,
    /// Base rate the bucket is compared against (0–1).
    #[serde(default)]
    pub base_rate: Option<f64>,
    /// Lift over the base rate (`hit_rate / base_rate`).
    #[serde(default)]
    pub lift: Option<f64>,
    /// Number of samples backing this bucket.
    pub sample_n: i64,
    /// Length of the outcome window in days. Present on history rows.
    #[serde(default)]
    pub window_days: Option<i64>,
    /// Lower bound of the out-of-sample test window (ISO 8601). Present on history rows.
    #[serde(default)]
    pub test_from: Option<String>,
    /// Upper bound of the out-of-sample test window (ISO 8601). Present on history rows.
    #[serde(default)]
    pub test_to: Option<String>,
}

/// One daily snapshot of a signal's per-bucket scorecard (drift series).
/// Only present when [`SignalPerformanceParams::history`] is `Some(true)`.
#[derive(Debug, Clone, Deserialize)]
pub struct SignalHistoryEntry {
    /// When this snapshot was computed (ISO 8601).
    pub as_of: String,
    pub buckets: Vec<SignalBucket>,
}

/// Out-of-sample, machine-readable reliability for a named signal (any tier).
/// Each nullable field is `None` when the underlying data was unavailable.
#[derive(Debug, Clone, Deserialize)]
pub struct SignalPerformance {
    /// Signal name (e.g. "coordination_count").
    pub signal: String,
    /// Metric family (e.g. "forward_return"). Absent before any data is computed.
    #[serde(default)]
    pub metric_type: Option<String>,
    /// Outcome label being measured (e.g. "peak_2x_6h"). Absent before any data is computed.
    #[serde(default)]
    pub outcome: Option<String>,
    /// Human-readable description of the backtest methodology.
    #[serde(default)]
    pub methodology: Option<String>,
    /// When the latest snapshot was computed (ISO 8601). Absent before any data is computed.
    #[serde(default)]
    pub as_of: Option<String>,
    /// Length of the outcome window in days.
    #[serde(default)]
    pub window_days: Option<i64>,
    /// Overall base rate for the signal (0–1).
    #[serde(default)]
    pub base_rate: Option<f64>,
    /// Lower bound of the out-of-sample test window (ISO 8601).
    #[serde(default)]
    pub test_from: Option<String>,
    /// Upper bound of the out-of-sample test window (ISO 8601).
    #[serde(default)]
    pub test_to: Option<String>,
    /// Per-bucket reliability rows for the latest snapshot.
    pub buckets: Vec<SignalBucket>,
    /// Per-day snapshot series — only present when `history=true` was requested.
    #[serde(default)]
    pub history: Option<Vec<SignalHistoryEntry>>,
    /// Note set when no performance data has been computed yet.
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

/// A catalog entry describing one available signal.
#[derive(Debug, Clone, Deserialize)]
pub struct SignalCatalogEntry {
    /// Signal name — pass to [`Signals::performance`](crate::api::signals::Signals::performance).
    pub name: String,
    /// Human-readable description of the backtest methodology.
    pub methodology: String,
    /// Fully-qualified URL to fetch this signal's live efficacy.
    pub performance_endpoint: String,
}

/// Discovery index for the Signal Scorecard (any tier).
#[derive(Debug, Clone, Deserialize)]
pub struct SignalsCatalog {
    /// Catalog name.
    pub name: String,
    /// Catalog description.
    pub description: String,
    /// The available signals and how to fetch each one's efficacy.
    pub signals: Vec<SignalCatalogEntry>,
    /// Link to human-readable docs.
    pub docs: String,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

// ─── Wallet Tracker ─────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize)]
pub struct WatchlistAddParams {
    pub wallet_address: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WatchlistUpdateParams {
    /// New label for the wallet, or `None` to clear it.
    pub label: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletEntry {
    pub wallet_address: String,
    pub label: Option<String>,
    pub added_at: String,
}

/// `POST /wallet-tracker/watchlist` (201) — the inserted row under `wallet`.
#[derive(Debug, Clone, Deserialize)]
pub struct WatchlistAddResponse {
    pub wallet: WalletEntry,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

/// `PATCH /wallet-tracker/watchlist/{address}` — the updated row under `wallet`.
#[derive(Debug, Clone, Deserialize)]
pub struct WatchlistUpdateResponse {
    pub wallet: WalletEntry,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WatchlistResponse {
    pub wallets: Vec<WalletEntry>,
    pub count: u32,
    pub limit: u32,
    pub remaining: u32,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletTrackerEvent {
    #[serde(default)]
    pub id: Option<String>,
    pub wallet_address: String,
    pub label: Option<String>,
    pub event_type: WalletTrackerEventType,
    #[serde(default)]
    pub action: Option<WalletTrackerAction>,
    pub block_time: i64,
    #[serde(default)]
    pub block_time_iso: Option<String>,
    pub token_mint: Option<String>,
    pub token_symbol: Option<String>,
    pub token_name: Option<String>,
    #[serde(default)]
    pub sol_amount: Option<f64>,
    pub token_amount: Option<f64>,
    pub price_per_token_sol: Option<f64>,
    pub counterparty: Option<String>,
    pub tx_signature: Option<String>,
    pub program: Option<String>,
    /// Authoritative chain position; null on rows written before slot capture.
    #[serde(default)]
    pub slot: Option<u64>,
    /// true = arrived through a replay (handover / reconnect), not live delivery.
    #[serde(default)]
    pub replayed: Option<bool>,
    /// When MadeOnSol ingested it (NOT chain time — order by `slot`).
    #[serde(default)]
    pub ingested_at: Option<String>,
    /// Alias of `ingested_at`.
    #[serde(default)]
    pub timestamp: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct WalletTrackerTradesParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<WalletTrackerAction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_type: Option<WalletTrackerEventType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletTrackerTradesResponse {
    pub events: Vec<WalletTrackerEvent>,
    pub count: u32,
    /// "slot" | "block_time" — the column this page was ordered by.
    #[serde(default)]
    pub ordered_by: Option<String>,
    #[serde(default)]
    pub next_cursor: Option<i64>,
    /// Pass back as `before_slot` under slot ordering.
    #[serde(default)]
    pub next_cursor_slot: Option<u64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletTrackerWalletStats {
    pub wallet_address: String,
    pub label: Option<String>,
    pub swap_count: u32,
    pub buys: u32,
    pub sells: u32,
    pub sol_bought: f64,
    pub sol_sold: f64,
    pub last_event_at: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct WalletTrackerSummaryParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<WalletTrackerSummaryPeriod>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletTrackerSummaryResponse {
    pub wallets: Vec<WalletTrackerWalletStats>,
    pub period: String,
}

#[derive(Debug, Clone, Deserialize)]
/// `DELETE /wallet-tracker/watchlist/{address}` — echoes the removed address.
pub struct WalletTrackerDeleteResponse {
    pub removed: String,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

// ─── Sniper: deshred pre-confirm pump.fun deploy feed (PRO + ULTRA) ─────────

/// Slot-window launch-snipe rollup (v0.22): buys landing in slots
/// `[deploy-1 .. deploy+3]`. Appears on sniper deploys (`footprint`) and in
/// token risk inputs (`sniper_footprint`).
///
/// `data_available = false` means the mint has no rows in the trade pipeline
/// (write-gate) — "not observable", NOT "0 snipes". `supply_pct` is
/// pump.fun-only (fixed 1B supply denominator) and `None` otherwise.
#[derive(Debug, Clone, Deserialize)]
pub struct SniperFootprint {
    pub buys: i64,
    pub buyers: i64,
    pub sol: f64,
    #[serde(default)]
    pub supply_pct: Option<f64>,
    /// How many of the window's buys came from known sniper wallets.
    pub sniper_wallet_buys: i64,
    pub data_available: bool,
    /// ISO 8601 — when the rollup was computed.
    pub as_of: String,
}

/// A pump.fun deploy detected via shred-level ("deshred") reconstruction,
/// ~500ms before the chain confirms it. Detection is pre-execution, so
/// `confirmed_on_chain` is `None` until reconciled.
#[derive(Debug, Clone, Deserialize)]
pub struct SniperDeploy {
    /// Stable action identity; deduplicate by this, not mint or signature alone.
    pub event_id: Option<String>,
    pub source: Option<String>,
    pub outer_instruction_index: Option<u32>,
    pub observation_stage: Option<String>,
    pub execution_status: Option<String>,
    pub transaction_version: Option<EarlyTransactionVersion>,
    pub transaction_config: Option<EarlyTransactionConfig>,
    pub fee_payer: Option<String>,
    pub mint: String,
    pub name: Option<String>,
    pub symbol: Option<String>,
    pub deployer_wallet: String,
    pub signature: String,
    pub slot: i64,
    pub detected_at: String,
    pub detection_region: String,
    pub deployer_tier: Option<String>,
    pub deployer_bond_rate: Option<f64>,
    pub deployer_total_bonded: Option<i64>,
    pub deployer_recent: Option<String>,
    /// Fraction of the deployer's labeled tokens that ran (peak >=60min after deploy) vs dumped.
    #[serde(default)]
    pub deployer_runner_rate: Option<f64>,
    /// Confidence denominator; gate on >=3.
    #[serde(default)]
    pub deployer_labeled_tokens: Option<i64>,
    pub confirmed_on_chain: Option<bool>,
    pub confirmed_at: Option<String>,
    /// v0.34 — ShredPrism: when a successful finalized outcome of this action
    /// was first observed (observation time). Always `None` for legacy deshred rows.
    #[serde(default)]
    pub finalized_at: Option<String>,
    /// v0.22 — slot-window snipe rollup. `None` for deploys younger than the
    /// rollup's ~10-min settle window or outside the trade-pipeline write-gate
    /// (absent, not zero).
    #[serde(default)]
    pub footprint: Option<SniperFootprint>,
    /// Dual-region delivery confirmation (transport-level).
    #[serde(default)]
    pub detection_confirmed: Option<bool>,
    /// "unverified" | "confirmed" | "corrected".
    #[serde(default)]
    pub attribution_status: Option<String>,
    #[serde(default)]
    pub attribution_checked_at: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct SniperRecentParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deployer_tier: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_bond_rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// ULTRA: narrow to your custom deployer watchlist (any tier).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub watchlist: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SniperRecentResponse {
    pub deploys: Vec<SniperDeploy>,
    pub count: u32,
    pub data_age_seconds: Option<i64>,
    #[serde(default)]
    pub watchlist_empty: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SniperByDeployerResponse {
    pub deployer: String,
    pub deploys: Vec<SniperDeploy>,
    pub count: u32,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct SniperByDeployerParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SniperWatchlistEntry {
    pub deployer_wallet: String,
    pub label: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SniperWatchlistResponse {
    pub deployers: Vec<SniperWatchlistEntry>,
    pub count: u32,
    pub limit: u32,
    pub remaining: u32,
}

/// Add one (`wallet`) or many (`wallets`, max 50) deployers, with an optional label.
#[derive(Debug, Clone, Default, Serialize)]
pub struct SniperWatchlistAddParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SniperWatchlistAddResponse {
    pub added: u32,
    #[serde(default)]
    pub deployers: Vec<String>,
    #[serde(default)]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SniperWatchlistRemoveResponse {
    pub removed: String,
}

// ─── Universal wallet (PRO+) ────────────────────────────────────────────────
// New 2026-05-20. Works on any Solana wallet — not just curated KOLs. Backed
// by FIFO cost-basis math over the last 90 days of token_trades. Cached in
// `wallet_analyses` with dynamic TTL (5min/1h/24h). Cache hits don't count
// against your daily quota.

#[derive(Debug, Clone, Deserialize)]
pub struct WalletStats {
    pub first_seen: String,
    pub last_seen: String,
    pub total_trades: u64,
    pub buys: u64,
    pub sells: u64,
    pub bought_sol: f64,
    pub sold_sol: f64,
    pub unique_tokens: u64,
    /// Lookback window in days — currently 90.
    pub window_days: u32,
}

/// Dump-cluster cohort counts for a wallet (rolling 42-day window, recomputed
/// daily — up to ~48h stale). `as_of` is the computation timestamp.
#[derive(Debug, Clone, Deserialize)]
pub struct WalletDumpCluster {
    pub dump_cohorts: i64,
    pub runner_cohorts: i64,
    pub total_cohorts: i64,
    pub as_of: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletFlags {
    pub is_kol: bool,
    pub kol_name: Option<String>,
    /// True if the wallet appears in `mv_alpha_wallets`.
    pub is_alpha_tracked: bool,
    /// Text enum `"none"` | `"low"` | `"medium"` | `"high"`; `None` when the
    /// wallet isn't alpha-tracked. Sourced from the alpha classifier.
    ///
    /// v0.22 type FIX: this was previously (mis)typed as `Option<f64>` — the
    /// wire value is a string enum, and a server bug made it always `null`
    /// before 2026-07-10; it now carries real values.
    pub bot_confidence: Option<String>,
    pub alpha_win_rate: Option<f64>,
    pub alpha_net_pnl_sol: Option<f64>,
    pub alpha_tokens_traded: Option<u64>,
    pub is_deployer: bool,
    pub deployer_tokens_deployed: Option<u64>,
    pub deployer_bonding_rate: Option<f64>,
    // v0.22 reputation flags. Scope caveat: all three derive from the pump.fun
    // trade pipeline — `false` means "not observed", NOT "verified clean".
    /// ≥5 tokens early-bought & ≥80% flipped <5min. Behavior-updated (~12min
    /// cron), so it can clear if the wallet reforms. Pipeline-scoped.
    #[serde(default)]
    pub is_sniper: bool,
    /// Bought >1 token in the same block, EVER — a lifetime flag.
    #[serde(default)]
    pub is_bundler: bool,
    /// ≥5 dump cohorts + 0 runner cohorts in a rolling 42-day window
    /// (recomputed daily, up to ~48h stale).
    #[serde(default)]
    pub is_dumper: bool,
    /// Raw dump-cluster cohort counts behind `is_dumper`; `None` when the
    /// wallet has no dump-cluster record.
    #[serde(default)]
    pub dump_cluster: Option<WalletDumpCluster>,
    /// v0.23.4 — semantics reminder carried in-band: `is_sniper` /
    /// `is_bundler` / `is_dumper` are launchpad-pipeline scoped, so `false`
    /// means "not observed in covered trades", not "verified clean".
    #[serde(default)]
    pub coverage_note: Option<String>,
}

// v1.8.1 enrichments — additive, all Option<...> so old SDK builds keep
// deserializing responses that omit them.

#[derive(Debug, Clone, Deserialize)]
pub struct WalletTopToken {
    pub token_mint: String,
    pub token_symbol: Option<String>,
    pub buys: u64,
    pub sells: u64,
    pub sol_in: f64,
    pub sol_out: f64,
    pub realized_pnl_sol: f64,
    pub current_mc_usd: Option<f64>,
    pub peak_mc_usd: Option<f64>,
    pub last_traded_at: String,
    /// `known` | `partial` | `unknown`.
    #[serde(default)]
    pub realized_status: Option<String>,
    #[serde(default)]
    pub unattributed_sells: Option<u64>,
    #[serde(default)]
    pub unknown_realized_cost_basis_sol: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletTradingStyle {
    pub total_trades: u64,
    pub avg_trade_size_sol: f64,
    /// 0–1: fraction of trades placed with `early_buyer_rank ≤ 10`.
    pub sniper_rate: f64,
    pub early_entries: u64,
    /// 0–1: fraction of tokens with both buys and sells.
    pub round_trip_rate: f64,
    pub tokens_with_round_trips: u64,
    pub median_hold_minutes: Option<f64>,
    /// "buy" | "sell" | "balanced".
    pub dominant_action: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletDeployerTierEntry {
    /// "elite" | "good" | "rising" | "moderate" | "cold" | "unranked".
    pub tier: String,
    pub count: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletDeployerBreakdown {
    pub total_tokens: u64,
    pub tracked_deployers: u64,
    pub by_tier: Vec<WalletDeployerTierEntry>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletRecentTrade {
    pub token_mint: String,
    pub token_symbol: Option<String>,
    /// "buy" | "sell".
    pub action: String,
    pub sol_amount: f64,
    pub block_time: i64,
    pub traded_at: String,
    pub tx_signature: String,
}

// ─── Wallet derived stats (v1.9) ────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
pub struct WalletStandoutTrade {
    pub token_mint: String,
    #[serde(default)]
    pub token_symbol: Option<String>,
    pub pnl_sol: f64,
    pub sol_in: f64,
    pub sol_out: f64,
    pub roi_pct: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletBiggestMiss {
    pub token_mint: String,
    #[serde(default)]
    pub token_symbol: Option<String>,
    pub actual_sol_out: f64,
    pub potential_sol_at_ath: f64,
    pub missed_sol: f64,
    pub ath_mc_usd: f64,
    #[serde(default)]
    pub sold_at_mc_usd: Option<f64>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum WalletVerdictTone {
    Green,
    Red,
    Amber,
    Muted,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletVerdict {
    pub label: String,
    pub description: String,
    pub tone: WalletVerdictTone,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletDerivedStats {
    #[serde(default)]
    pub win_rate: Option<f64>,
    #[serde(default)]
    pub roi_pct: Option<f64>,
    pub total_realized_pnl_sol: f64,
    #[serde(default)]
    pub best_trade: Option<WalletStandoutTrade>,
    #[serde(default)]
    pub worst_trade: Option<WalletStandoutTrade>,
    #[serde(default)]
    pub biggest_miss: Option<WalletBiggestMiss>,
    #[serde(default)]
    pub verdict: Option<WalletVerdict>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletStatsResponse {
    pub address: String,
    /// None when the wallet has no trades in the 90-day window but does
    /// appear in one of the flag tables.
    pub stats: Option<WalletStats>,
    pub flags: WalletFlags,
    /// Top traded tokens with realized PnL (v1.8.1+).
    #[serde(default)]
    pub top_tokens: Vec<WalletTopToken>,
    /// Trading-style signals (v1.8.1+).
    #[serde(default)]
    pub trading_style: Option<WalletTradingStyle>,
    /// Pump.fun deployer-tier distribution (v1.8.1+).
    #[serde(default)]
    pub deployer_breakdown: Option<WalletDeployerBreakdown>,
    /// Last 10 raw trades with symbols joined (v1.8.1+).
    #[serde(default)]
    pub recent_trades: Vec<WalletRecentTrade>,
    /// Derived analytics: win rate, ROI, best/worst trade, biggest miss, verdict (v1.9+).
    #[serde(default)]
    pub derived: Option<WalletDerivedStats>,
    /// v0.23.4 — trade-coverage disclosure; when `in_scope` is `false` an
    /// empty `stats` block means "outside the write-gate", not "never traded".
    #[serde(default)]
    pub coverage: Option<TokenTradesCoverage>,
    /// Server 2026-10-01 — `Some(true)` only when the 90-day aggregation
    /// failed: `stats: None` is then UNKNOWN, not an inactive wallet.
    #[serde(default)]
    pub stats_unavailable: Option<bool>,
    /// `Some(true)` only when one or more enrichment queries failed; see
    /// `degraded_fields`.
    #[serde(default)]
    pub enrichment_unavailable: Option<bool>,
    /// Enrichment blocks whose query failed (`"top_tokens"`,
    /// `"trading_style"`, `"deployer_breakdown"`, `"recent_trades"`,
    /// `"biggest_miss"` = `derived.biggest_miss`). Their empty / `None` value
    /// is UNKNOWN, not "no data"; retry later.
    #[serde(default)]
    pub degraded_fields: Option<Vec<String>>,
    /// `fresh` | `stale` (last complete result, at most 5 min old) | `unavailable`.
    #[serde(default)]
    pub stats_status: Option<String>,
    #[serde(default)]
    pub stats_computed_at: Option<String>,
    #[serde(default)]
    pub pnl_basis_note: Option<String>,
    #[serde(default)]
    pub incomplete_reasons: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletBestWorstTrade {
    pub token_mint: String,
    pub realized_sol: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletPnlSummary {
    pub realized_sol: f64,
    pub unrealized_sol: f64,
    pub total_pnl_sol: f64,
    pub total_bought_sol: f64,
    pub total_sold_sol: f64,
    /// Closed-position win count (not per-trade).
    pub wins: u64,
    pub losses: u64,
    pub win_rate: Option<f64>,
    /// Gross wins / gross losses. None when no losses (undefined math).
    pub profit_factor: Option<f64>,
    pub avg_hold_minutes: Option<u64>,
    pub median_hold_minutes: Option<u64>,
    /// Running peak-to-trough drawdown on the realized SOL curve.
    pub max_drawdown_sol: f64,
    pub open_positions_count: u64,
    pub closed_positions_count: u64,
    pub total_tokens_traded: u64,
    pub best_realized: Option<WalletBestWorstTrade>,
    pub worst_realized: Option<WalletBestWorstTrade>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletPnlCurvePoint {
    /// YYYY-MM-DD (UTC).
    pub date: String,
    pub day_pnl: f64,
    pub cumulative_pnl: f64,
    pub trades: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletClosedPosition {
    pub token_mint: String,
    pub buy_count: u64,
    pub sell_count: u64,
    pub bought_sol: f64,
    pub sold_sol: f64,
    pub pnl_sol: f64,
    /// `realized_sol / total_bought_sol × 100`.
    pub roi_pct: Option<f64>,
    /// First buy → last sell, in minutes.
    pub hold_minutes: Option<u64>,
    pub result: String,
    pub first_trade: Option<String>,
    pub last_trade: Option<String>,
    /// `known` | `partial` | `unknown`.
    #[serde(default)]
    pub realized_status: Option<String>,
    #[serde(default)]
    pub unknown_realized_cost_basis_sol: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletOpenPosition {
    pub position_basis: Option<String>,
    pub holding_status: Option<String>,
    pub holding_unverified_reason: Option<String>,
    pub cost_basis_status: Option<String>,
    pub holding: Option<WalletPositionHolding>,
    pub token_mint: String,
    pub token_amount: f64,
    pub cost_basis_sol: f64,
    pub avg_entry_price_sol: f64,
    /// Live from mc-tracker. None if the mint has no current price.
    pub current_price_sol: Option<f64>,
    pub current_value_sol: Option<f64>,
    pub unrealized_sol: Option<f64>,
    pub unrealized_pct: Option<f64>,
    pub first_buy_at: Option<String>,
    pub buys_in_position: u64,
    /// `unknown` on `scope=recent` answers that miss older trades.
    #[serde(default)]
    pub pre_scope_cost_basis: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletPnlNotes {
    /// Cost basis is observable only from this timestamp onwards.
    pub cost_basis_observable_from: String,
    /// Present when the 50k-trade hard cap was hit.
    #[serde(default)]
    pub truncated_trades: Option<u64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletPnlResponse {
    pub holding_check: Option<WalletHoldingCheck>,
    pub address: String,
    pub window_days: u32,
    pub summary: WalletPnlSummary,
    /// Sparse daily UTC buckets — only days with at least one realized event.
    pub pnl_curve: Vec<WalletPnlCurvePoint>,
    /// Sorted by `pnl_sol` DESC — best winners first.
    pub closed_positions: Vec<WalletClosedPosition>,
    pub open_positions: Vec<WalletOpenPosition>,
    pub notes: WalletPnlNotes,
    #[serde(default)]
    pub cache_hit: Option<bool>,
    /// Only present on cache hits.
    #[serde(default)]
    pub computed_at: Option<String>,
    /// Only present on cache misses.
    #[serde(default)]
    pub ttl_seconds: Option<u64>,
    /// v0.23.4 — trade-coverage disclosure; `in_scope: Some(false)` means the
    /// PnL is built from zero covered trades, not that the wallet never traded.
    #[serde(default)]
    pub coverage: Option<TokenTradesCoverage>,
    /// Age of the cached analysis.
    #[serde(default)]
    pub cache_age_seconds: Option<u64>,
    /// "head_checked" | "unverified".
    #[serde(default)]
    pub cache_validation: Option<String>,
    /// e.g. "new_activity" — a stale cache hit was recomputed.
    #[serde(default)]
    pub cache_invalidated: Option<String>,
    #[serde(default)]
    pub data_contract: Option<DataContract>,
    #[serde(default)]
    pub incomplete_reasons: Option<Vec<String>>,
    /// `scope=recent` only.
    #[serde(default)]
    pub covers_full_window: Option<bool>,
    /// `scope=recent` only.
    #[serde(default)]
    pub trade_cap: Option<u32>,
    /// `scope=recent` only.
    #[serde(default)]
    pub trades_used: Option<u32>,
    /// `scope=recent` only: `trade_cap` | `time_budget`.
    #[serde(default)]
    pub truncated_by: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletPositionsResponse {
    pub holding_check: Option<WalletHoldingCheck>,
    pub address: String,
    pub positions: Vec<WalletOpenPosition>,
    #[serde(default)]
    pub cache_hit: Option<bool>,
    #[serde(default)]
    pub computed_at: Option<String>,
    #[serde(default)]
    pub ttl_seconds: Option<u64>,
    /// v0.23.4 — trade-coverage disclosure (`None` on older cached responses).
    #[serde(default)]
    pub coverage: Option<TokenTradesCoverage>,
    /// Age of the cached analysis.
    #[serde(default)]
    pub cache_age_seconds: Option<u64>,
    /// "head_checked" | "unverified".
    #[serde(default)]
    pub cache_validation: Option<String>,
    /// e.g. "new_activity" — a stale cache hit was recomputed.
    #[serde(default)]
    pub cache_invalidated: Option<String>,
    #[serde(default)]
    pub incomplete_reasons: Option<Vec<String>>,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum WalletTradeAction {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct WalletTradesParams {
    /// 1–500; default 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// From `next_cursor` of a previous response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<WalletTradeAction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_mint: Option<String>,
    /// Unix epoch seconds; default now-90d.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<i64>,
    /// Unix epoch seconds; default now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub until: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletTrade {
    pub tx_signature: String,
    pub token_mint: String,
    pub action: String,
    pub sol_amount: f64,
    pub token_amount: f64,
    /// This trade's executed price — `sol_amount / token_amount`. Added
    /// 2026-08-16; this route returned amounts and no price before. Same
    /// definition as [`TokenTrade::price_sol`].
    #[serde(default)]
    pub price_sol: Option<f64>,
    /// [`WalletTrade::price_sol`] in USD.
    #[serde(default)]
    pub price_usd: Option<f64>,
    /// Canonical pool price near this trade's slot — NOT this trade's price.
    #[serde(default)]
    pub market_price_sol: Option<f64>,
    /// [`WalletTrade::market_price_sol`] in USD.
    #[serde(default)]
    pub market_price_usd: Option<f64>,
    pub block_time: i64,
    pub traded_at: String,
    #[serde(default)]
    pub market_price_observed_at: Option<String>,
    /// `observed` | `not_recorded` | `not_applicable`.
    #[serde(default)]
    pub market_price_observed_at_status: Option<String>,
    /// `mc_tracker`.
    #[serde(default)]
    pub market_price_source: Option<String>,
    /// `last_measured_market_price` = NOT the price at this trade.
    #[serde(default)]
    pub market_price_semantics: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletTradesFilters {
    pub action: Option<String>,
    pub token_mint: Option<String>,
    pub since: i64,
    pub until: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletTradesResponse {
    pub address: String,
    pub trades: Vec<WalletTrade>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
    pub filters: WalletTradesFilters,
    /// v0.23.4 — trade-coverage disclosure; an empty tape with `in_scope:
    /// Some(false)` means "outside the write-gate", not "never traded".
    #[serde(default)]
    pub coverage: Option<TokenTradesCoverage>,
}

// ─── Wallet batch classify (/wallet/batch/classify, v0.22) ──────────────────

/// Request body for [`Wallet::batch_classify`](crate::api::wallet::Wallet::batch_classify).
#[derive(Debug, Clone, Serialize)]
pub struct WalletBatchRequest {
    /// 1–100 base58 wallet addresses. Duplicates are removed server-side.
    pub wallets: Vec<String>,
}

/// Reputation flags for one wallet in a batch-classify response. Field values
/// match the `flags` block of [`WalletStatsResponse`] exactly.
///
/// Scope caveat: `is_sniper` / `is_bundler` / `is_dumper` derive from the
/// pump.fun trade pipeline — `false` means "not observed", NOT "verified
/// clean". `is_bundler` is a lifetime flag; `is_dumper` uses a rolling 42-day
/// window (recomputed daily, up to ~48h stale).
#[derive(Debug, Clone, Deserialize)]
pub struct WalletClassification {
    pub label_coverage: Option<HashMap<String, LabelCoverageEntry>>,
    pub address: String,
    pub is_sniper: bool,
    pub is_bundler: bool,
    pub is_dumper: bool,
    pub is_kol: bool,
    #[serde(default)]
    pub kol_name: Option<String>,
    /// Text enum `"none"` | `"low"` | `"medium"` | `"high"`; `None` when the
    /// wallet isn't alpha-tracked.
    #[serde(default)]
    pub bot_confidence: Option<String>,
    /// Raw dump-cluster cohort counts behind `is_dumper`; `None` when the
    /// wallet has no dump-cluster record.
    #[serde(default)]
    pub dump_cluster: Option<WalletDumpCluster>,
}

/// Response of [`Wallet::batch_classify`](crate::api::wallet::Wallet::batch_classify).
#[derive(Debug, Clone, Deserialize)]
pub struct WalletBatchClassifyResponse {
    pub rule_version: Option<String>,
    pub evidence_horizon: Option<HashMap<String, String>>,
    /// One entry per unique input wallet, in de-duplicated input order.
    pub wallets: Vec<WalletClassification>,
    /// Number of unique wallets classified.
    pub count: u32,
    /// ISO 8601 — when the batch was computed.
    pub as_of: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct WalletHoldingsParams {
    /// 1–500; default 200.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Minimum USD value per holding; default 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_value_usd: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Holding {
    pub mint: String,
    pub symbol: Option<String>,
    pub name: Option<String>,
    pub amount: f64,
    /// Raw base-unit amount as a decimal string (no precision loss).
    pub amount_raw: String,
    pub decimals: u32,
    /// "spl" | "token2022".
    pub token_program: String,
    pub price_usd: Option<f64>,
    pub value_usd: Option<f64>,
    pub market_cap_usd: Option<f64>,
    pub is_bonded: Option<bool>,
    pub trade_derived_amount: Option<f64>,
    /// On-chain amount minus trade-derived net position — exposes non-swap
    /// flows (airdrops, insider funding, wallet-hopping).
    pub transfer_delta: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletHoldingsSummary {
    pub token_accounts: u32,
    pub non_zero: u32,
    pub returned: u32,
    pub priced: u32,
    pub total_value_usd: f64,
    pub truncated: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletHoldingsResponse {
    pub address: String,
    pub sol_balance: f64,
    pub holdings: Vec<Holding>,
    pub summary: WalletHoldingsSummary,
    pub verified_at: String,
    pub trade_window_days: u32,
    #[serde(default)]
    pub cache_hit: Option<bool>,
    #[serde(default)]
    pub ttl_seconds: Option<u64>,
    /// v0.23.4 — trade-coverage disclosure for the trade-derived enrichments
    /// (`transfer_delta`, cost-basis fields); the holdings themselves are live
    /// on-chain reads and unaffected.
    #[serde(default)]
    pub coverage: Option<TokenTradesCoverage>,
}

// ─── Tools ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Default, Serialize)]
pub struct ToolsSearchParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Tool {
    pub name: String,
    pub slug: String,
    pub tagline: String,
    pub website_url: String,
    #[serde(default)]
    pub logo_url: Option<String>,
    pub categories: Vec<String>,
    #[serde(default)]
    pub pricing_model: Option<String>,
    #[serde(default)]
    pub average_rating: Option<f64>,
    #[serde(default)]
    pub review_count: Option<u32>,
    #[serde(default)]
    pub health_score: Option<f64>,
    #[serde(default)]
    pub url: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ToolsSearchResponse {
    pub tools: Vec<Tool>,
    pub count: u32,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

// ─── Streaming ──────────────────────────────────────────────────────────────

/// Your WebSocket streaming token, as returned by
/// [`Stream::get_token`](crate::api::stream::Stream::get_token) and
/// [`Stream::rotate_token`](crate::api::stream::Stream::rotate_token).
///
/// **Stream tokens do not expire** (since 2026-08-27). `get_token` returns the
/// same value on every call; it only stops working when your subscription
/// lapses or you explicitly rotate it (`{"rotate": true}` — the previous value
/// then stays valid for 60 s so live sockets can reconnect). A WebSocket close
/// code `4001` means "mint a new token", never "the timer ran out".
#[derive(Debug, Clone, Deserialize)]
pub struct StreamToken {
    /// Present only for activated ShredPrism and ULTRA/BUSINESS/ENTERPRISE.
    pub early_ws_url: Option<String>,
    pub early_stream: Option<EarlyStreamGuide>,
    pub token: String,
    /// Always `None` since 2026-08-27 — stream tokens do not expire; kept for
    /// wire compatibility. Do not schedule refreshes on it.
    #[serde(default)]
    pub expires_at: Option<String>,
    /// Always `None` since 2026-08-27 — stream tokens do not expire; kept for
    /// wire compatibility.
    #[serde(default)]
    pub next_refresh_at: Option<String>,
    /// `Some(true)` when this call replaced an existing token (a
    /// `{"rotate": true}` request — see
    /// [`Stream::rotate_token`](crate::api::stream::Stream::rotate_token));
    /// `Some(false)` when the existing token was returned unchanged or was
    /// minted for the first time. `None` from servers older than 2026-08-27.
    #[serde(default)]
    pub rotated: Option<bool>,
    /// Human-readable lifetime statement from the server: the token does not
    /// expire, is identical on every call, and dies only on subscription lapse
    /// or an explicit rotation. `None` from servers older than 2026-08-27.
    #[serde(default)]
    pub lifetime: Option<String>,
    pub ws_url: String,
    /// Only present for ULTRA-tier subscribers.
    #[serde(default)]
    pub dex_ws_url: Option<String>,
    pub usage: String,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
    /// Example subscribe frame.
    #[serde(default)]
    pub subscribe_example: Option<serde_json::Value>,
    #[serde(default)]
    pub channels: Option<serde_json::Value>,
    #[serde(default)]
    pub token_prices: Option<StreamChannelGuide>,
    #[serde(default)]
    pub rhc_token_prices: Option<StreamChannelGuide>,
    #[serde(default)]
    pub named_subscriptions: Option<StreamChannelGuide>,
}

/// A single live WebSocket session for your account, as returned by
/// [`Stream::sessions`](crate::api::stream::Stream::sessions).
#[derive(Debug, Clone, Deserialize)]
pub struct StreamSession {
    /// Numeric session id (serialized as a string). Pass to
    /// [`Stream::kill_session`](crate::api::stream::Stream::kill_session).
    pub id: String,
    /// Originating service: `"ws-streaming"` or `"dex-stream"`.
    pub service: String,
    pub tier: String,
    pub channels: Vec<String>,
    pub connected_at: String,
    #[serde(default)]
    pub remote_ip: Option<String>,
    /// Messages pushed to this socket so far.
    pub messages_sent: u64,
}

/// Response of [`Stream::sessions`](crate::api::stream::Stream::sessions).
#[derive(Debug, Clone, Deserialize)]
pub struct StreamSessionsResponse {
    pub sessions: Vec<StreamSession>,
    pub count: u32,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

/// Response of [`Stream::kill_session`](crate::api::stream::Stream::kill_session).
#[derive(Debug, Clone, Deserialize)]
pub struct StreamSessionEvicted {
    pub evicted: bool,
    pub id: String,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

// ─── Webhooks ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize)]
pub struct WebhookCreateParams {
    pub url: String,
    pub events: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct WebhookUpdateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<HashMap<String, serde_json::Value>>,
    /// Pause (`false`) or resume (`true`). Resuming resets `consecutive_failures`.
    /// (Replaces `status`, which the API never read.)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
}

/// Last-24 h delivery summary on `GET /webhooks` rows.
#[derive(Debug, Clone, Deserialize)]
pub struct WebhookDeliverySummary {
    pub total_24h: u64,
    pub success_24h: u64,
    pub failed_24h: u64,
    /// Percent, one decimal; 100 when there were no deliveries.
    pub success_rate: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Webhook {
    pub id: i64,
    pub url: String,
    pub events: Vec<String>,
    #[serde(default)]
    pub filters: Option<HashMap<String, serde_json::Value>>,
    pub is_active: bool,
    pub created_at: String,
    /// On list / get.
    #[serde(default)]
    pub last_delivered_at: Option<String>,
    /// On list / get.
    #[serde(default)]
    pub consecutive_failures: Option<u32>,
    /// On list only.
    #[serde(default)]
    pub delivery_summary: Option<WebhookDeliverySummary>,
}

/// The webhook row on `POST /webhooks` — the only response that carries `secret`.
#[derive(Debug, Clone, Deserialize)]
pub struct CreatedWebhook {
    pub id: i64,
    pub url: String,
    /// HMAC signing secret — shown once; store it.
    pub secret: String,
    pub events: Vec<String>,
    #[serde(default)]
    pub filters: Option<HashMap<String, serde_json::Value>>,
    pub is_active: bool,
    pub created_at: String,
}

/// `POST /webhooks` (201).
#[derive(Debug, Clone, Deserialize)]
pub struct WebhookCreateResponse {
    pub webhook: CreatedWebhook,
    pub note: String,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

/// One recent delivery on `GET /webhooks/{id}`.
#[derive(Debug, Clone, Deserialize)]
pub struct WebhookDelivery {
    pub event_type: String,
    #[serde(default)]
    pub status_code: Option<i64>,
    #[serde(default)]
    pub response_time_ms: Option<i64>,
    pub delivered_at: String,
    #[serde(default)]
    pub error: Option<String>,
}

/// `GET /webhooks/{id}`.
#[derive(Debug, Clone, Deserialize)]
pub struct WebhookGetResponse {
    pub webhook: Webhook,
    #[serde(default)]
    pub recent_deliveries: Vec<WebhookDelivery>,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

/// The row on `PATCH /webhooks/{id}` (no `created_at`; carries `updated_at`).
#[derive(Debug, Clone, Deserialize)]
pub struct UpdatedWebhook {
    pub id: i64,
    pub url: String,
    pub events: Vec<String>,
    #[serde(default)]
    pub filters: Option<HashMap<String, serde_json::Value>>,
    pub is_active: bool,
    pub updated_at: String,
}

/// `PATCH /webhooks/{id}`.
#[derive(Debug, Clone, Deserialize)]
pub struct WebhookUpdateResponse {
    pub webhook: UpdatedWebhook,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WebhookListResponse {
    pub webhooks: Vec<Webhook>,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
/// `DELETE /webhooks/{id}`.
pub struct WebhookDeleteResponse {
    pub deleted: bool,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

// ─── /me — v0.8 (server-side v1.7, 2026-05-12) ───────────────────────────────

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum ApiTier {
    Basic,
    Trader,
    Pro,
    Ultra,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MeQuotaWindow {
    pub limit: u64,
    pub used: u64,
    pub remaining: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MeDailyQuota {
    pub limit: u64,
    pub used: u64,
    pub remaining: u64,
    pub resets_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MeBurstQuota {
    pub limit: u64,
    pub used: u64,
    pub remaining: u64,
    pub window_seconds: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MeQuota {
    pub daily: MeDailyQuota,
    pub burst: MeBurstQuota,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MeSubscription {
    pub status: String,
    pub billing_cycle: String,
    pub current_period_end: Option<String>,
    pub started_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MeFeatureSlot {
    pub limit: u32,
    #[serde(default)]
    pub used: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MeFeatureUsage {
    pub webhooks: MeFeatureSlot,
    pub ws_connections: MeFeatureSlot,
    pub dex_connections: MeFeatureSlot,
    pub copytrade_wallets: MeFeatureSlot,
    pub copytrade_rules: MeFeatureSlot,
    pub coordination_rules: MeFeatureSlot,
    pub first_touch_subscriptions: MeFeatureSlot,
    pub wallet_tracker_watchlist: MeWatchlistSlot,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MeWatchlistSlot {
    #[serde(default)]
    pub used: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MeResponse {
    pub subscriber: String,
    pub tier: String,
    pub tier_label: String,
    pub subscription: Option<MeSubscription>,
    pub quota: MeQuota,
    pub features: MeFeatureUsage,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

// ─── /tokens (directory list) — v0.8 ─────────────────────────────────────────

#[derive(Debug, Clone, Default, Serialize)]
pub struct TokensListParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_mc: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_mc: Option<f64>,
    /// Default 2000. Set Some(0.0) to disable the dust floor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_liq: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_h: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_dex: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authority_revoked: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_token2022: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_lp_burnt_pct: Option<f64>,
    /// Post-filter: organic-volume floor in last 1h.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_volume_1h_usd: Option<f64>,
    /// Post-filter: MEV/bot share ceiling as % of total.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_mev_share_pct: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mc_change_1h_min_pct: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mc_change_1h_max_pct: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
    /// Lower bound on `liquidity_to_mc_ratio` (`liquidity_usd / market_cap`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_liq_mc_ratio: Option<f64>,
    /// Upper bound on `liquidity_to_mc_ratio`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_liq_mc_ratio: Option<f64>,
    /// Filter tokens by deployer reputation tier (e.g. `"elite"`, `"good"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deployer_tier: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TokenSummary {
    pub lp_secured_pct: Option<f64>,
    pub lp_secured_basis: Option<String>,
    pub lp_locked_until: Option<String>,
    pub mint: String,
    pub symbol: Option<String>,
    pub name: Option<String>,
    pub price_usd: Option<f64>,
    pub market_cap_usd: Option<f64>,
    pub fdv_usd: Option<f64>,
    pub liquidity_usd: Option<f64>,
    pub primary_dex: Option<String>,
    pub authorities_revoked: bool,
    pub lp_burnt_pct: Option<f64>,
    pub is_token_2022: bool,
    pub last_trade_time: Option<String>,
    pub mc_change_5m_pct: Option<f64>,
    pub mc_change_1h_pct: Option<f64>,
    pub organic_volume_1h_usd: Option<f64>,
    pub mev_share_pct: Option<f64>,
    /// Liquidity-to-MC ratio (`liquidity_usd / market_cap`).
    pub liquidity_to_mc_ratio: Option<f64>,
    /// Deployer reputation tier (e.g. `"elite"`, `"good"`, `"unranked"`).
    pub deployer_tier: Option<String>,
    /// Verified LP burn/lock evidence only; null = unknown (see `lp_burn_status`).
    #[serde(default)]
    pub lp_burned: Option<bool>,
    /// "verified" | "not_verified" | "unknown".
    #[serde(default)]
    pub lp_burn_status: Option<String>,
    /// Token-SUPPLY burn detected (not an LP burn); null = unknown.
    #[serde(default)]
    pub token_supply_burn_detected: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TokensListPagination {
    pub limit: u32,
    pub offset: u32,
    pub returned: u32,
    pub has_more: bool,
    pub post_filtered: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TokensListResponse {
    pub tokens: Vec<TokenSummary>,
    pub pagination: TokensListPagination,
    pub filters: serde_json::Value,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
    /// Present when a deprecated parameter (e.g. `lp_burned=`) was sent.
    #[serde(default)]
    pub deprecations: Option<Vec<ParamDeprecation>>,
}

// ─── Price alerts (v1.9) ────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PriceAlertDeliveryMode {
    Webhook,
    Websocket,
    Both,
}

impl PriceAlertDeliveryMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Webhook => "webhook",
            Self::Websocket => "websocket",
            Self::Both => "both",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PriceAlertStatus {
    Watching,
    Dipped,
    Recovered,
    Expired,
}

impl PriceAlertStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Watching => "watching",
            Self::Dipped => "dipped",
            Self::Recovered => "recovered",
            Self::Expired => "expired",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct PriceAlertCreateParams {
    /// Solana mint address.
    pub token_mint: String,
    /// Drop % threshold (0.01–99.99). Alert fires when MC drops below baseline x (1 - drop_pct/100).
    pub drop_pct: f64,
    /// Recovery % threshold (0.01–1000). After dip fires, alert fires again when MC rises
    /// above dip_low x (1 + recovery_pct/100). Optional.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovery_pct: Option<f64>,
    /// Optional label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Default: "webhook".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_mode: Option<PriceAlertDeliveryMode>,
    /// Required when delivery_mode is "webhook" or "both". Must be HTTPS.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct PriceAlertUpdateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_mode: Option<PriceAlertDeliveryMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PriceAlert {
    pub id: i64,
    #[serde(default)]
    pub name: Option<String>,
    pub token_mint: String,
    #[serde(default)]
    pub token_symbol: Option<String>,
    pub baseline_mc_usd: f64,
    pub drop_pct: f64,
    #[serde(default)]
    pub recovery_pct: Option<f64>,
    pub status: PriceAlertStatus,
    #[serde(default)]
    pub dip_low_mc_usd: Option<f64>,
    #[serde(default)]
    pub dip_fired_at: Option<String>,
    pub delivery_mode: PriceAlertDeliveryMode,
    #[serde(default)]
    pub webhook_url: Option<String>,
    pub is_active: bool,
    pub expires_at: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PriceAlertListResponse {
    pub alerts: Vec<PriceAlert>,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PriceAlertCreateResponse {
    pub alert: PriceAlert,
    /// One-time HMAC secret. Save it — will not be shown again.
    #[serde(default)]
    pub webhook_secret: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PriceAlertGetResponse {
    pub alert: PriceAlert,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PriceAlertUpdateResponse {
    pub alert: PriceAlert,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PriceAlertDeleteResponse {
    pub deleted: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PriceAlertEvent {
    pub id: i64,
    pub alert_id: i64,
    /// "dip" or "recovery".
    pub event_type: String,
    pub fired_at: String,
    pub token_mint: String,
    pub baseline_mc_usd: f64,
    pub current_mc_usd: f64,
    #[serde(default)]
    pub drop_pct_actual: Option<f64>,
    #[serde(default)]
    pub dip_low_mc_usd: Option<f64>,
    #[serde(default)]
    pub recovery_pct_actual: Option<f64>,
    pub delivered: bool,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct PriceAlertEventsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alert_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PriceAlertEventsResponse {
    pub events: Vec<PriceAlertEvent>,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

// ─── Almost-bonded (/tokens/almost-bonded) — v0.18 ──────────────────────────

/// Sort order for [`Token::almost_bonded`](crate::api::token::Token::almost_bonded).
/// Defaults to [`AlmostBondedSort::VelocityDesc`] server-side when unset.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum AlmostBondedSort {
    /// Fastest bonding-progress velocity first (default).
    #[default]
    VelocityDesc,
    /// Closest to graduation first.
    ProgressDesc,
    /// Shortest estimated time-to-bond first.
    EtaAsc,
}

impl AlmostBondedSort {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::VelocityDesc => "velocity_desc",
            Self::ProgressDesc => "progress_desc",
            Self::EtaAsc => "eta_asc",
        }
    }
}

/// Query params for [`Token::almost_bonded`](crate::api::token::Token::almost_bonded).
/// Unset fields are omitted from the query string.
#[derive(Debug, Clone, Default, Serialize)]
pub struct AlmostBondedParams {
    /// Lower bound on bonding progress (percent, 0–100).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_progress: Option<f64>,
    /// Upper bound on bonding progress (percent, 0–100).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_progress: Option<f64>,
    /// Lower bound on bonding-progress velocity (percentage points per minute).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_velocity_pct_per_min: Option<f64>,
    /// Upper bound on token age in minutes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_age_minutes: Option<f64>,
    /// Filter by deployer reputation tier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deployer_tier: Option<DeployerTier>,
    /// Only tokens whose mint+freeze authorities are revoked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authority_revoked: Option<bool>,
    /// Lower bound on liquidity (USD).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_liq: Option<f64>,
    /// Sort order — defaults to `velocity_desc`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<AlmostBondedSort>,
    /// Max number of tokens to return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// A pre-bond pump.fun token near graduation. Nullable fields are `None` when
/// the underlying data was unavailable.
#[derive(Debug, Clone, Deserialize)]
pub struct AlmostBondedToken {
    pub venue_source: Option<String>,
    pub mint: String,
    #[serde(default)]
    pub symbol: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    /// Bonding-curve progress toward graduation (percent, 0–100).
    pub progress_pct: f64,
    /// Bonding-progress velocity (percentage points per minute).
    #[serde(default)]
    pub velocity_pct_per_min: Option<f64>,
    /// Estimated minutes until graduation at the current velocity.
    #[serde(default)]
    pub eta_minutes: Option<f64>,
    /// Whether progress has stalled (no recent forward movement).
    pub stalled: bool,
    /// Real SOL reserves currently in the bonding curve.
    #[serde(default)]
    pub real_sol_reserves: Option<f64>,
    #[serde(default)]
    pub market_cap_usd: Option<f64>,
    #[serde(default)]
    pub liquidity_usd: Option<f64>,
    /// Whether mint+freeze authorities are revoked.
    pub authorities_revoked: bool,
    /// Deployer reputation tier (e.g. `"elite"`, `"good"`, `"unranked"`).
    #[serde(default)]
    pub deployer_tier: Option<String>,
    #[serde(default)]
    pub age_minutes: Option<f64>,
}

/// Pre-bond pump.fun tokens near graduation, ranked by velocity (PRO/ULTRA).
#[derive(Debug, Clone, Deserialize)]
pub struct AlmostBondedResponse {
    pub tokens: Vec<AlmostBondedToken>,
    pub filters: serde_json::Value,
    pub returned: u32,
    pub note: String,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

// ─── Contract parity 2026-10-03 (shapes from src/app/api/v1/** route source) ───

/// One pump.fun token on `GET /deployer-hunter/{wallet}` (`pump_tokens[]`).
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerPumpToken {
    pub mint: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub symbol: String,
    #[serde(default)]
    pub image_uri: String,
    #[serde(default)]
    pub creator: String,
    /// Unix milliseconds as reported by pump.fun (0 = unknown).
    #[serde(default)]
    pub created_timestamp: f64,
    #[serde(default)]
    pub complete: bool,
    #[serde(default)]
    pub ath_market_cap: f64,
    #[serde(default)]
    pub usd_market_cap: f64,
    #[serde(default)]
    pub market_cap: f64,
    #[serde(default)]
    pub reply_count: f64,
    #[serde(default)]
    pub pool_address: Option<String>,
    #[serde(default)]
    pub pump_swap_pool: Option<String>,
}

/// `overlap_meta` on `GET /kol/compare`.
#[derive(Debug, Clone, Deserialize)]
pub struct KolOverlapMeta {
    pub window_start: String,
    pub min_wallets: u32,
    /// Qualifying tokens in the window; null when the read failed.
    #[serde(default)]
    pub total: Option<u64>,
    pub returned: u32,
    #[serde(default)]
    pub has_more: Option<bool>,
    pub complete: bool,
}

/// `summary` on `GET /kol/tokens/{mint}`.
#[derive(Debug, Clone, Deserialize)]
pub struct KolTokenFlowSummary {
    pub kol_count: u32,
    pub total_bought_sol: f64,
    pub total_sold_sol: f64,
    pub net_flow_sol: f64,
    /// "accumulating" | "distributing".
    pub signal: String,
}

/// One KOL on `GET /kol/tokens/{mint}` (`kols[]`).
#[derive(Debug, Clone, Deserialize)]
pub struct KolTokenFlowKol {
    #[serde(default)]
    pub name: Option<String>,
    pub wallet: String,
    pub buy_count: u32,
    pub sell_count: u32,
    /// SOL bought.
    pub total_bought: f64,
    /// SOL sold.
    pub total_sold: f64,
    pub net_sol: f64,
    /// "net_buyer" | "net_seller" | "neutral".
    pub position: String,
    #[serde(default)]
    pub first_trade: Option<String>,
    #[serde(default)]
    pub last_trade: Option<String>,
}

/// `kol` block on `GET /kol/{wallet}`.
#[derive(Debug, Clone, Deserialize)]
pub struct KolProfileIdentity {
    #[serde(default)]
    pub name: Option<String>,
    pub wallet: String,
    #[serde(default)]
    pub twitter_url: Option<String>,
    #[serde(default)]
    pub strategy_tag: Option<String>,
    #[serde(default)]
    pub auto_strategy_tag: Option<String>,
}

/// `stats` block on `GET /kol/{wallet}`.
#[derive(Debug, Clone, Deserialize)]
pub struct KolProfileStats {
    pub pnl: f64,
    pub buy_count: u32,
    pub sell_count: u32,
    pub volume: f64,
    /// Absent when no closed position exists.
    #[serde(default)]
    pub win_rate: Option<f64>,
}

/// `peer_ranks` on `GET /kol/{wallet}` (percentiles vs the KOL set).
#[derive(Debug, Clone, Deserialize)]
pub struct KolPeerRanks {
    #[serde(default)]
    pub percentile_pnl_7d: Option<f64>,
    #[serde(default)]
    pub percentile_winrate_7d: Option<f64>,
    #[serde(default)]
    pub percentile_pnl_30d: Option<f64>,
    #[serde(default)]
    pub percentile_winrate_30d: Option<f64>,
    #[serde(default)]
    pub percentile_early_entry_30d: Option<f64>,
}

/// One row on `GET /kol/scouts/leaderboard`.
#[derive(Debug, Clone, Deserialize)]
pub struct KolScout {
    pub wallet: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub avatar_url: Option<String>,
    #[serde(default)]
    pub twitter_url: Option<String>,
    /// "S" | "A" | "B" | "C".
    #[serde(default)]
    pub scout_tier: Option<String>,
    #[serde(default)]
    pub first_touches_30d: Option<u64>,
    #[serde(default)]
    pub avg_followers_4h: Option<f64>,
    #[serde(default)]
    pub swarm_3plus_pct: Option<f64>,
    #[serde(default)]
    pub swarm_5plus_pct: Option<f64>,
    #[serde(default)]
    pub computed_at: Option<String>,
}

/// `GET /kol/scouts/leaderboard`.
#[derive(Debug, Clone, Deserialize)]
pub struct KolScoutLeaderboardResponse {
    pub scouts: Vec<KolScout>,
    pub count: u32,
}

/// One event on `GET /kol/coordination/history`.
#[derive(Debug, Clone, Deserialize)]
pub struct KolCoordinationHistoryEvent {
    pub token_mint: String,
    pub fired_at: String,
    pub coordination_score: f64,
    /// Fires deduplicated into this event.
    pub total_fires: u32,
    pub kol_buyers: u32,
    #[serde(default)]
    pub current_mc_usd: Option<f64>,
    #[serde(default)]
    pub current_price_usd: Option<f64>,
}

/// `GET /kol/coordination/history`.
#[derive(Debug, Clone, Deserialize)]
pub struct KolCoordinationHistoryResponse {
    pub events: Vec<KolCoordinationHistoryEvent>,
    pub count: u32,
}

/// Per-channel guide blocks on `POST /stream/token` (`token_prices`,
/// `rhc_token_prices`, `named_subscriptions`).
#[derive(Debug, Clone, Deserialize)]
pub struct StreamChannelGuide {
    #[serde(default)]
    pub subscribe_example: Option<serde_json::Value>,
    #[serde(default)]
    pub mint_cap: Option<u32>,
    #[serde(default)]
    pub address_cap: Option<u32>,
    #[serde(default)]
    pub coalesce_ms: Option<u64>,
    #[serde(default)]
    pub max_per_connection: Option<u32>,
    #[serde(default)]
    pub note: Option<String>,
}

/// `deployer_identity` on `/token/{mint}` and `/token/batch`.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenDeployerIdentity {
    /// "resolved" | "unknown" | "lookup_failed".
    pub identity_status: String,
    #[serde(default)]
    pub history_status: Option<String>,
    #[serde(default)]
    pub address: Option<String>,
    /// "deployer_tokens" | "pending_deploys".
    #[serde(default)]
    pub source: Option<String>,
}

/// `signal_stats.dump_cluster_count` on buyer-quality.
#[derive(Debug, Clone, Deserialize)]
pub struct BuyerQualityDumpClusterStat {
    pub value: u32,
    /// "k>=1" | "k>=3" | "k>=5".
    pub bucket: String,
    /// "dump" | "runner".
    pub outcome: String,
    pub hit_rate: f64,
    pub base_rate: f64,
    pub lift: f64,
    pub sample_n: u64,
    pub window_days: u32,
    pub as_of: String,
    #[serde(default)]
    pub summary: Option<String>,
}

/// `signal_stats` on `GET /tokens/{mint}/buyer-quality`.
#[derive(Debug, Clone, Deserialize)]
pub struct BuyerQualitySignalStats {
    #[serde(default)]
    pub dump_cluster_count: Option<BuyerQualityDumpClusterStat>,
}

/// `assessment` on token risk.
#[derive(Debug, Clone, Deserialize)]
pub struct RiskAssessment {
    /// "complete" | "incomplete" (score is a lower bound).
    pub status: String,
    #[serde(default)]
    pub unknown_inputs: Vec<String>,
    #[serde(default)]
    pub not_assessed: Vec<String>,
    #[serde(default)]
    pub explanations: HashMap<String, String>,
}

/// `resolved_from` on `GET /tokens/{mint}/risk` (a pool address was passed).
#[derive(Debug, Clone, Deserialize)]
pub struct RiskResolvedFrom {
    pub address: String,
    /// "pool".
    pub kind: String,
    #[serde(default)]
    pub dex: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
}

/// `POST /webhooks/test`.
#[derive(Debug, Clone, Deserialize)]
pub struct WebhookTestResponse {
    pub success: bool,
    #[serde(default)]
    pub status_code: Option<u16>,
    #[serde(default)]
    pub response_time_ms: Option<u64>,
    #[serde(default)]
    pub event: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
}

// ── Copy-trade subscriptions (PRO+) ──────────────────────────────────────────

/// A warning attached to a copy-trade rule (e.g. untracked source wallets).
#[derive(Debug, Clone, Deserialize)]
pub struct CopytradeRuleWarning {
    pub code: String,
    pub message: String,
}

/// A copy-trade rule.
#[derive(Debug, Clone, Deserialize)]
pub struct CopytradeSubscription {
    pub id: i64,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub source_wallets: Vec<String>,
    #[serde(default)]
    pub min_trade_sol: Option<f64>,
    /// "buy" | "sell" | "both".
    #[serde(default)]
    pub only_action: Option<String>,
    /// "fixed" | "proportional" | "percent_source".
    #[serde(default)]
    pub sizing_mode: Option<String>,
    #[serde(default)]
    pub sizing_amount: Option<f64>,
    /// "webhook" | "websocket" | "both".
    #[serde(default)]
    pub delivery_mode: Option<String>,
    #[serde(default)]
    pub webhook_url: Option<String>,
    #[serde(default)]
    pub min_mc_usd: Option<f64>,
    #[serde(default)]
    pub max_mc_usd: Option<f64>,
    #[serde(default)]
    pub is_active: Option<bool>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
    /// Deprecated 2026-10-04 (kept, still filled): source wallets that are tracked
    /// KOL wallets. KOL enrichment only under `source_admission` `any_wallet`; under
    /// the legacy `kol_only` engine only these fire. `None` = lookup failed.
    #[serde(default)]
    pub source_wallets_tracked: Option<Vec<String>>,
    /// Deprecated 2026-10-04 (kept, still filled): source wallets that are not
    /// tracked KOL wallets. They fire like any other wallet under `any_wallet`.
    #[serde(default)]
    pub source_wallets_untracked: Option<Vec<String>>,
    /// Present only when something needs attention (legacy `kol_only`).
    #[serde(default)]
    pub warnings: Option<Vec<CopytradeRuleWarning>>,
    /// Server 2026-10-04 — whether the rule can fire right now, separate from
    /// `is_active`: `eligible`, or an infrastructure state `monitoring_pending`
    /// (rule changed after the engine's last load, live within seconds),
    /// `monitoring_unavailable` (engine / trade stream not reporting, see
    /// `monitoring_reasons`), `source_capacity_unavailable`. Legacy `kol_only`:
    /// `no_tracked_sources` | `unknown`.
    #[serde(default)]
    pub operational_state: Option<String>,
    /// Server 2026-10-04 — which trades the RUNNING engine admits: `any_wallet`
    /// (any valid wallet, KOL or not) or legacy `kol_only`. `None` = unknown
    /// (legacy semantics).
    #[serde(default)]
    pub source_admission: Option<String>,
    /// Server 2026-10-04 — present only with `operational_state`
    /// `monitoring_unavailable`: e.g. `trade_stream_stale`, `source_producer_stale`,
    /// `map_stale`, `engine_state_stale`.
    #[serde(default)]
    pub monitoring_reasons: Option<Vec<String>>,
    /// Server 2026-12-06 — live delivery of this rule's signals over the last
    /// 7 days. `None` = absent or `null` (the summary could not be read:
    /// unknown, not zero).
    #[serde(default)]
    pub delivery_7d: Option<CopytradeDelivery7d>,
}

/// Live delivery of a copy-trade rule's signals over the last 7 days (server
/// 2026-12-06). A signal is created when the source wallet trades and then
/// pushed (WebSocket and/or webhook); `not_delivered_*` count signals created
/// but not pushed live, by reason. A rule with no signals in the window has
/// `signals = Some(0)`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CopytradeDelivery7d {
    #[serde(default)]
    pub window_days: Option<u32>,
    /// Signals created in the window.
    #[serde(default)]
    pub signals: Option<u64>,
    /// Signals written to a live socket or accepted by the webhook.
    #[serde(default)]
    pub delivered: Option<u64>,
    /// Created while no WebSocket connection was open.
    #[serde(default)]
    pub not_delivered_ws_not_connected: Option<u64>,
    /// Created while a connection was open but not subscribed to the copy-trade
    /// channel.
    #[serde(default)]
    pub not_delivered_ws_not_subscribed: Option<u64>,
    /// Not delivered for another reason (webhook failure, replay dropped, ...).
    #[serde(default)]
    pub not_delivered_other: Option<u64>,
    #[serde(default)]
    pub last_signal_at: Option<String>,
    #[serde(default)]
    pub last_delivered_at: Option<String>,
}

/// Body for `POST /copytrade/subscriptions`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct CopytradeSubscriptionCreateParams {
    pub source_wallets: Vec<String>,
    pub sizing_amount: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_trade_sol: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only_action: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sizing_mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_mode: Option<String>,
    /// HTTPS; required unless `delivery_mode` is "websocket".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_mc_usd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_mc_usd: Option<f64>,
}

/// Body for `PATCH /copytrade/subscriptions/{id}` — only set fields are sent.
#[derive(Debug, Clone, Default, Serialize)]
pub struct CopytradeSubscriptionUpdateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_wallets: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_trade_sol: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only_action: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sizing_mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sizing_amount: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_mc_usd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_mc_usd: Option<f64>,
}

/// `GET /copytrade/subscriptions`.
#[derive(Debug, Clone, Deserialize)]
pub struct CopytradeSubscriptionListResponse {
    pub subscriptions: Vec<CopytradeSubscription>,
}

/// `GET` / `POST` / `PATCH` on a single copy-trade rule.
#[derive(Debug, Clone, Deserialize)]
pub struct CopytradeSubscriptionResponse {
    pub subscription: CopytradeSubscription,
    #[serde(default)]
    pub warnings: Option<Vec<CopytradeRuleWarning>>,
    /// One-time HMAC secret (create, or PATCH that set the first webhook_url). Save it.
    #[serde(default)]
    pub webhook_secret: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

/// `DELETE /copytrade/subscriptions/{id}`.
#[derive(Debug, Clone, Deserialize)]
pub struct CopytradeSubscriptionDeleteResponse {
    pub deleted: bool,
}

/// Query for `GET /copytrade/signals`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct CopytradeSignalsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_id: Option<i64>,
    /// ISO-8601; signals fired at or after.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// 1–500 (default 50).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_mc_usd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_mc_usd: Option<f64>,
}

/// One fired copy-trade signal.
#[derive(Debug, Clone, Deserialize)]
pub struct CopytradeSignal {
    pub economic_action_id: Option<String>,
    pub identity_version: Option<u32>,
    pub source_actor: Option<String>,
    pub co_actors: Option<Vec<String>>,
    pub id: i64,
    pub subscription_id: i64,
    pub fired_at: String,
    pub source_wallet: String,
    /// "buy" | "sell".
    pub action: String,
    pub token_mint: String,
    #[serde(default)]
    pub token_symbol: Option<String>,
    #[serde(default)]
    pub token_name: Option<String>,
    #[serde(default)]
    pub source_sol_amount: Option<f64>,
    #[serde(default)]
    pub suggested_sol_amount: Option<f64>,
    #[serde(default)]
    pub tx_signature: Option<String>,
    #[serde(default)]
    pub delivered: Option<bool>,
    #[serde(default)]
    pub delivered_at: Option<String>,
    #[serde(default)]
    pub market_cap_usd_at_trade: Option<f64>,
    #[serde(default)]
    pub price_usd_at_trade: Option<f64>,
    #[serde(default)]
    pub market_cap_usd: Option<f64>,
    #[serde(default)]
    pub last_price_usd: Option<f64>,
    #[serde(default)]
    pub mc_change_pct: Option<HashMap<String, Option<f64>>>,
    #[serde(default)]
    pub volume_usd: Option<HashMap<String, f64>>,
    #[serde(default)]
    pub mev_volume_pct: Option<HashMap<String, Option<f64>>>,
    #[serde(default)]
    pub history_age_seconds: Option<u64>,
}

/// `GET /copytrade/signals`.
#[derive(Debug, Clone, Deserialize)]
pub struct CopytradeSignalsResponse {
    pub signals: Vec<CopytradeSignal>,
}

// ── KOL roster / manifests / token search ────────────────────────────────────

/// Query for `GET /kol/wallets`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct KolWalletsParams {
    /// 1–500 (default 200).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// 0–5000.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
    /// "true" (default) | "false" | "all".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<String>,
    /// Name substring, 1–40 chars.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strategy: Option<String>,
}

/// One tracked KOL wallet (roster only — no performance numbers).
#[derive(Debug, Clone, Deserialize)]
pub struct KolRosterWallet {
    pub wallet_address: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub twitter_url: Option<String>,
    #[serde(default)]
    pub avatar_url: Option<String>,
    #[serde(default)]
    pub strategy_tag: Option<String>,
    #[serde(default)]
    pub twitter_followers: Option<u64>,
    #[serde(default)]
    pub follow_count: u64,
    #[serde(default)]
    pub is_active: bool,
    #[serde(default)]
    pub tracked_since: Option<String>,
}

/// `GET /kol/wallets`.
#[derive(Debug, Clone, Deserialize)]
pub struct KolWalletsResponse {
    pub wallets: Vec<KolRosterWallet>,
    pub count: u32,
    pub total: u64,
    pub limit: u32,
    pub offset: u32,
    pub has_more: bool,
}

/// Query for `GET /manifests`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct ManifestsParams {
    /// Dataset name (`[a-z0-9_]`); omitted = latest manifest of every dataset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dataset: Option<String>,
    /// 1–365.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// One nightly dataset manifest.
#[derive(Debug, Clone, Deserialize)]
pub struct DatasetManifest {
    pub dataset: String,
    pub data_as_of: String,
    #[serde(default)]
    pub produced_at: Option<String>,
    #[serde(default)]
    pub producer: Option<String>,
    #[serde(default)]
    pub ts_column: Option<String>,
    #[serde(default)]
    pub rows_24h: Option<i64>,
    #[serde(default)]
    pub min_ts: Option<String>,
    #[serde(default)]
    pub max_ts: Option<String>,
    /// Planner estimate, not an exact count.
    #[serde(default)]
    pub row_count_estimate: Option<i64>,
    #[serde(default)]
    pub schema_hash: Option<String>,
    #[serde(default)]
    pub fingerprint: Option<String>,
}

/// `GET /manifests`.
#[derive(Debug, Clone, Deserialize)]
pub struct ManifestsResponse {
    pub manifests: Vec<DatasetManifest>,
    pub count: u32,
    #[serde(default)]
    pub dataset: Option<String>,
    #[serde(default)]
    pub methodology_version: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

/// Query for `GET /tokens/search`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct TokenSearchParams {
    /// 1–64 chars: symbol, name or mint prefix.
    pub q: String,
    /// 1–50 (default 10).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// One `GET /tokens/search` hit.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenSearchResult {
    pub mint: String,
    #[serde(default)]
    pub symbol: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    /// How the query matched (e.g. exact symbol, prefix, name).
    #[serde(rename = "match", default)]
    pub match_kind: Option<String>,
    #[serde(default)]
    pub market_cap_usd: Option<f64>,
    #[serde(default)]
    pub liquidity_usd: Option<f64>,
    #[serde(default)]
    pub primary_dex: Option<String>,
    #[serde(default)]
    pub last_trade_at: Option<String>,
    #[serde(default)]
    pub image_url: Option<String>,
    #[serde(default)]
    pub twitter: Option<String>,
    #[serde(default)]
    pub website: Option<String>,
}

/// `GET /tokens/search`.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenSearchResponse {
    pub q: String,
    pub count: u32,
    pub results: Vec<TokenSearchResult>,
    #[serde(default)]
    pub note: Option<String>,
}

// ── Top traders (PRO+) ───────────────────────────────────────────────────────

/// Query for `GET /tokens/{mint}/top-traders`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct TopTradersParams {
    /// Capped per tier (PRO / ULTRA).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
    /// "pnl" (default) | "roi".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_days: Option<u32>,
    /// Default 0.1.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_bought_sol: Option<f64>,
}

/// One ranked trader.
#[derive(Debug, Clone, Deserialize)]
pub struct TopTrader {
    pub rank: u32,
    pub wallet: String,
    pub trades: u64,
    pub buys: u64,
    pub sells: u64,
    pub bought_sol: f64,
    pub sold_sol: f64,
    pub realized_pnl_sol: f64,
    /// v0.34 — `None` when still holding and the token has no price (FIFO).
    #[serde(default)]
    pub unrealized_pnl_sol: Option<f64>,
    #[serde(default)]
    pub total_pnl_sol: Option<f64>,
    #[serde(default)]
    pub held_value_sol: Option<f64>,
    #[serde(default)]
    pub roi: Option<f64>,
    /// v0.34 — FIFO only: tokens sold without an observed earlier buy
    /// (excluded from realized PnL). `None` under `average_cost`.
    #[serde(default)]
    pub unmatched_sell_tokens: Option<f64>,
    /// v0.34 — FIFO only: `true` when every sold token matched an observed
    /// buy. `None` under `average_cost`.
    #[serde(default)]
    pub cost_basis_complete: Option<bool>,
    #[serde(default)]
    pub still_holding: Option<bool>,
    pub first_trade_at: String,
    pub last_trade_at: String,
    pub is_kol: bool,
    #[serde(default)]
    pub kol_name: Option<String>,
    #[serde(default)]
    pub is_alpha_tracked: bool,
    #[serde(default)]
    pub bot_confidence: Option<String>,
    #[serde(default)]
    pub historical_win_rate: Option<f64>,
    #[serde(default)]
    pub historical_pnl_sol: Option<f64>,
    #[serde(default)]
    pub historical_tokens: Option<u64>,
    /// `known` | `partial` | `unknown` (unknown, not a loss).
    #[serde(default)]
    pub realized_status: Option<String>,
    #[serde(default)]
    pub unattributed_sells: Option<u64>,
    /// Not in realized_pnl_sol or ROI.
    #[serde(default)]
    pub unknown_realized_cost_basis_sol: Option<f64>,
    /// FIFO only; None under average_cost.
    #[serde(default)]
    pub unknown_consideration_trades: Option<u64>,
    /// FIFO only.
    #[serde(default)]
    pub unknown_cost_tokens_sold: Option<f64>,
    /// FIFO only; while > 0 unrealized/total PnL are None.
    #[serde(default)]
    pub open_unknown_cost_tokens: Option<f64>,
    /// `verified` | `inferred` | `unknown`.
    #[serde(default)]
    pub cost_basis_evidence: Option<String>,
    /// `inferred` | `unknown` (never `verified` here).
    #[serde(default)]
    pub holding_evidence: Option<String>,
}

/// `summary` on top traders.
#[derive(Debug, Clone, Deserialize)]
pub struct TopTradersSummary {
    pub returned: u32,
    pub known_kols: u32,
    pub known_alpha_wallets: u32,
    pub net_realized_pnl_sol: f64,
}

/// `GET /tokens/{mint}/top-traders`.
#[derive(Debug, Clone, Deserialize)]
pub struct TopTradersResponse {
    pub mint: String,
    pub sort: String,
    pub window_days: u32,
    /// v0.34 — `fifo` (same cost basis as `/wallet/{address}/pnl`) or
    /// `average_cost` (legacy fallback).
    #[serde(default)]
    pub cost_method: Option<String>,
    #[serde(default)]
    pub cost_method_note: Option<String>,
    pub traders: Vec<TopTrader>,
    pub summary: TopTradersSummary,
    #[serde(default)]
    pub coverage: Option<TokenTradesCoverage>,
    #[serde(default)]
    pub data_contract: Option<DataContract>,
    #[serde(default)]
    pub incomplete_reasons: Option<Vec<String>>,
}

// ── Wallet batch / flags / funding / list score ──────────────────────────────

/// Body for `POST /wallet/batch/trades`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct WalletBatchTradesParams {
    /// 1–50 base58 wallets.
    pub wallets: Vec<String>,
    /// Unix seconds; only trades strictly after. Default / floor: 90 days ago.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<i64>,
    /// 1–100 (default 20), newest first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit_per_wallet: Option<u32>,
    /// "buy" | "sell".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
}

/// One trade on `POST /wallet/batch/trades`.
#[derive(Debug, Clone, Deserialize)]
pub struct WalletBatchTrade {
    pub tx_signature: String,
    pub token_mint: String,
    pub action: String,
    pub sol_amount: f64,
    pub token_amount: f64,
    /// Executed price (SOL per token); null for dust / zero-SOL legs.
    #[serde(default)]
    pub price_sol: Option<f64>,
    #[serde(default)]
    pub price_usd: Option<f64>,
    /// Canonical pool price near the trade — NOT this trade's price.
    #[serde(default)]
    pub market_price_sol: Option<f64>,
    #[serde(default)]
    pub market_price_usd: Option<f64>,
    pub block_time: i64,
    pub traded_at: String,
}

/// Per-wallet block on `POST /wallet/batch/trades`.
#[derive(Debug, Clone, Deserialize)]
pub struct WalletBatchTradesEntry {
    pub wallet: String,
    pub count: u32,
    pub trades: Vec<WalletBatchTrade>,
}

/// `coverage` on `POST /wallet/batch/trades`.
#[derive(Debug, Clone, Deserialize)]
pub struct WalletBatchTradesCoverage {
    #[serde(default)]
    pub history_start_days: Option<u32>,
    #[serde(default)]
    pub scope: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

/// `POST /wallet/batch/trades`.
#[derive(Debug, Clone, Deserialize)]
pub struct WalletBatchTradesResponse {
    pub wallets: Vec<WalletBatchTradesEntry>,
    pub since: i64,
    /// Pass back as `since` to page forward.
    pub next_since: i64,
    pub limit_per_wallet: u32,
    #[serde(default)]
    pub coverage: Option<WalletBatchTradesCoverage>,
}

/// Query for `GET /wallet/{address}/flags`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct WalletFlagsParams {
    /// ISO-8601 with offset; default now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// "true" to include the raw snapshot history.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub history: Option<String>,
}

/// One source's state on `GET /wallet/{address}/flags`. The source's own flag
/// fields are kept in `flags`.
#[derive(Debug, Clone, Deserialize)]
pub struct WalletFlagSource {
    pub snapshot_at: String,
    pub active: bool,
    /// true = recorded before `as_of` and unchanged by then.
    pub carried: bool,
    #[serde(flatten)]
    pub flags: HashMap<String, serde_json::Value>,
}

/// One raw snapshot (`history=true`).
#[derive(Debug, Clone, Deserialize)]
pub struct WalletFlagSnapshot {
    pub source: String,
    pub flags: HashMap<String, serde_json::Value>,
    pub snapshot_at: String,
}

/// `GET /wallet/{address}/flags` — point-in-time reputation flags.
#[derive(Debug, Clone, Deserialize)]
pub struct WalletFlagsResponse {
    pub wallet: String,
    pub as_of: String,
    /// Sources active at `as_of`.
    pub flagged: Vec<String>,
    /// Per source; null = no snapshot at or before `as_of`.
    pub sources: HashMap<String, Option<WalletFlagSource>>,
    #[serde(default)]
    pub funding: Option<serde_json::Value>,
    #[serde(default)]
    pub history: Option<Vec<WalletFlagSnapshot>>,
    #[serde(default)]
    pub note: Option<String>,
}

/// Query for `GET /wallet/{address}/funding`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct WalletFundingParams {
    /// 1–20 (default 10).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// 0–100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
}

/// A transaction reference in funding evidence.
#[derive(Debug, Clone, Deserialize)]
pub struct FundingTx {
    pub tx: String,
    #[serde(default)]
    pub explorer_url: Option<String>,
}

/// An aggregated funding link (funder → recipient, one asset).
#[derive(Debug, Clone, Deserialize)]
pub struct FundingTransferLink {
    pub asset: String,
    #[serde(default)]
    pub symbol: Option<String>,
    #[serde(default)]
    pub decimals: Option<u32>,
    /// Raw integer amount as a string (no precision loss).
    pub amount_raw: String,
    #[serde(default)]
    pub amount: Option<String>,
    pub transfer_count: u64,
    #[serde(default)]
    pub first_seen: Option<String>,
    #[serde(default)]
    pub last_seen: Option<String>,
    #[serde(default)]
    pub transactions: Vec<FundingTx>,
}

/// `funder_label` on a shared funder.
#[derive(Debug, Clone, Deserialize)]
pub struct FundingFunderLabel {
    pub label: String,
    pub category: String,
    #[serde(default)]
    pub verified: Option<bool>,
}

/// Another tracked wallet funded by the same funder.
#[derive(Debug, Clone, Deserialize)]
pub struct FundingConnectedWallet {
    pub address: String,
    #[serde(default)]
    pub explorer_url: Option<String>,
    #[serde(default)]
    pub tracked_as: Vec<String>,
    #[serde(default)]
    pub transfers: Vec<FundingTransferLink>,
}

/// One shared funder of the wallet.
#[derive(Debug, Clone, Deserialize)]
pub struct FundingSharedFunder {
    pub funder: String,
    #[serde(default)]
    pub funder_explorer_url: Option<String>,
    #[serde(default)]
    pub funder_label: Option<FundingFunderLabel>,
    /// Exchange / service funder: a common source, not a connection signal.
    #[serde(default)]
    pub service_funder: bool,
    #[serde(default)]
    pub to_this_wallet: Vec<FundingTransferLink>,
    #[serde(default)]
    pub connected_wallets: Vec<FundingConnectedWallet>,
}

/// Pagination over `shared_funders`.
#[derive(Debug, Clone, Deserialize)]
pub struct FundingPagination {
    pub limit: u32,
    pub offset: u32,
    pub total: u64,
    pub has_more: bool,
}

/// `GET /wallet/{address}/funding` — shared-funder evidence (PRO+). Evidence of a
/// funding connection, not proof of common ownership.
#[derive(Debug, Clone, Deserialize)]
pub struct WalletFundingResponse {
    pub wallet_coverage: Option<WalletFundingCoverage>,
    pub chain: String,
    pub chain_id: String,
    pub native_asset: String,
    pub address: String,
    /// "ok" | "partial_coverage" | "not_tracked" | "not_started" | "collection_disabled" | "collection_stale".
    pub status: String,
    pub summary: String,
    pub shared_funders: Vec<FundingSharedFunder>,
    pub pagination: FundingPagination,
    /// Collector coverage (mode, heartbeat, tracked intervals, known gaps).
    pub coverage: serde_json::Value,
    pub disclaimer: String,
    /// Direct funding facts (PRO); `relationships` inside it are ULTRA+.
    #[serde(default)]
    pub direct_funding: Option<serde_json::Value>,
}

/// Body for `POST /wallet-list/score`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct WalletListScoreParams {
    /// 1–200 base58 wallets.
    pub wallets: Vec<String>,
}

/// Reputation flags on a scored wallet.
#[derive(Debug, Clone, Deserialize)]
pub struct WalletListReputation {
    pub is_sniper: bool,
    pub is_bundler: bool,
    pub is_dumper: bool,
    pub is_kol: bool,
    #[serde(default)]
    pub kol_name: Option<String>,
    #[serde(default)]
    pub bot_confidence: Option<String>,
}

/// One wallet on `POST /wallet-list/score`.
#[derive(Debug, Clone, Deserialize)]
pub struct WalletListScoreEntry {
    pub address: String,
    /// "scored" | "no_trades" | "not_computed".
    pub status: String,
    /// 0–100; null when not scored or no closed positions.
    #[serde(default)]
    pub score: Option<f64>,
    /// The wallet PnL summary (same shape as GET /wallet/{address}/pnl `summary`).
    #[serde(default)]
    pub pnl: Option<serde_json::Value>,
    pub reputation: WalletListReputation,
    #[serde(default)]
    pub cache_hit: Option<bool>,
    #[serde(default)]
    pub computed_at: Option<String>,
    #[serde(default)]
    pub cache_age_seconds: Option<u64>,
    /// Why it was not computed (live-compute cap).
    #[serde(default)]
    pub message: Option<String>,
}

/// `POST /wallet-list/score` (ENTERPRISE).
#[derive(Debug, Clone, Deserialize)]
pub struct WalletListScoreResponse {
    pub wallets: Vec<WalletListScoreEntry>,
    pub count: u32,
    pub scored: u32,
    pub cached: u32,
    pub computed_now: u32,
    pub no_trades: u32,
    pub not_computed: u32,
    pub max_wallets: u32,
    pub max_live_compute: u32,
    pub score_methodology: String,
    pub as_of: String,
}

/// A deprecated-parameter disclosure on `GET /tokens`.
#[derive(Debug, Clone, Deserialize)]
pub struct ParamDeprecation {
    pub param: String,
    pub status: String,
    #[serde(default)]
    pub matches: Option<String>,
    #[serde(default)]
    pub replacement: Option<String>,
}

// ─── Deployer activity timeline (/deployer-hunter/{wallet}/activity) ──────────

/// Query params for [`Deployer::activity`](crate::api::deployer::Deployer::activity).
/// `limit` is clamped server-side (PRO/ULTRA 100, BUSINESS 500); `since`
/// (ISO 8601) is clamped to the plan window; `types` is a comma list
/// (`launch,dev_buy,dev_sell,creator_transferred,fee_claim,funding_in,capital_out`).
#[derive(Debug, Clone, Default, Serialize)]
pub struct DeployerActivityParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub types: Option<String>,
}

/// One timeline event. Fields present depend on `event_type` (wire key
/// `type`); addresses are raw facts of the concrete event, never identity
/// claims. Unknown or new fields land in `extra`, so additive event types
/// never break deserialization.
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerActivityEvent {
    pub id: String,
    #[serde(rename = "type")]
    pub event_type: String,
    /// Time of the event itself (the window applies to this).
    pub at: String,
    /// `chain` | `ingest` | `chain_or_ingest`.
    pub time_basis: String,
    /// Dev transfer / dev trade rows restored after a delivery gap (history only). getBlock recovery has
    /// `time_basis` `chain`; spool replay keeps the original receive time (`ingest`).
    #[serde(default)]
    pub recovered: Option<bool>,
    /// When the recovery wrote the row (only with `recovered: true`).
    #[serde(default)]
    pub recovered_at: Option<String>,
    /// Received live but classified after a parked creator lookup; `at` stays the receive time.
    #[serde(default)]
    pub late_classified: Option<bool>,
    /// Counterparties of a transfer aggregate per (tx, token, direction, actor); `None` on older rows.
    #[serde(default)]
    pub counterparty_count: Option<u32>,
    #[serde(default)]
    pub mint: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub symbol: Option<String>,
    #[serde(default)]
    pub launchpad: Option<String>,
    #[serde(default)]
    pub bonded_at: Option<String>,
    /// launch: whether the creator paid the create fee (`None` = unknown). The payer address is never in a PRO response.
    #[serde(default)]
    pub fee_payer_is_creator: Option<bool>,
    #[serde(default)]
    pub external_fee_payer: Option<bool>,
    #[serde(default)]
    pub dev_buy_sol: Option<f64>,
    #[serde(default)]
    pub dev_buy_tokens: Option<f64>,
    #[serde(default)]
    pub dev_buy_supply_pct: Option<f64>,
    #[serde(default)]
    pub own_token: Option<bool>,
    #[serde(default)]
    pub sol: Option<f64>,
    #[serde(default)]
    pub tokens: Option<f64>,
    #[serde(default)]
    pub price_usd: Option<f64>,
    #[serde(default)]
    pub first_at: Option<String>,
    #[serde(default)]
    pub last_at: Option<String>,
    #[serde(default)]
    pub aggregate: Option<bool>,
    #[serde(default)]
    pub from: Option<String>,
    #[serde(default)]
    pub to: Option<String>,
    /// `in` | `out`.
    #[serde(default)]
    pub direction: Option<String>,
    /// `creator` | `platform_admin` | `other_signer` | `unknown`.
    #[serde(default)]
    pub initiated_by: Option<String>,
    #[serde(default)]
    pub tx: Option<String>,
    /// fee_claim: `direct` | `social`.
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub amount_raw: Option<String>,
    #[serde(default)]
    pub quote_mint: Option<String>,
    /// funding_in: the funder address.
    #[serde(default)]
    pub source: Option<String>,
    /// capital_out: the recipient address.
    #[serde(default)]
    pub recipient: Option<String>,
    #[serde(default)]
    pub asset: Option<String>,
    #[serde(default)]
    pub decimals: Option<i64>,
    #[serde(default)]
    pub transfer_count: Option<i64>,
    #[serde(default)]
    pub sample_tx_ids: Option<Vec<String>>,
    #[serde(default)]
    pub first_tx: Option<String>,
    /// v0.34 — realtime dev-event actor: the developer, or (ULTRA+ identity
    /// projection) a proven linked wallet.
    #[serde(default)]
    pub actor_wallet: Option<String>,
    /// v0.34 — `deployer` | `linked_wallet`.
    #[serde(default)]
    pub actor_role: Option<String>,
    /// v0.34 — exact base-unit amount (u64 as a decimal string) for realtime dev events.
    #[serde(default)]
    pub token_amount_raw: Option<String>,
    #[serde(default)]
    pub venue: Option<String>,
    /// v0.34 — class of the raw transfer counterparty (the raw `counterparty`
    /// address itself stays in `extra`; never an identity claim).
    #[serde(default)]
    pub counterparty_class: Option<String>,
    #[serde(flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

/// Per-family coverage. `complete: false` means part of the window lies
/// outside the online store (trade months only in the archive) or the
/// boundary is unknown: never read an empty family as "nothing happened".
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerActivityFamilyCoverage {
    pub source: String,
    pub retention: String,
    #[serde(default)]
    pub scope: Option<String>,
    pub truncated: bool,
    pub loaded: bool,
    pub complete: bool,
    #[serde(default)]
    pub complete_from: Option<String>,
    #[serde(default)]
    pub archive_required_before: Option<String>,
    pub boundary_known: bool,
    /// `no_attributed_launch` when the family was not queried because it cannot apply.
    #[serde(default)]
    pub skipped_reason: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerActivityCoverage {
    /// `observed` | `partial`.
    pub status: String,
    pub families: HashMap<String, DeployerActivityFamilyCoverage>,
    pub future_events_dropped: i64,
    pub note: String,
}

/// A `{from, to}` range plus the per-range flags (`source`, `clamped`,
/// `max_days`, `served`, `reason`), present on the ranges that carry them.
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerActivityRange {
    #[serde(default)]
    pub from: Option<String>,
    #[serde(default)]
    pub to: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub clamped: Option<bool>,
    #[serde(default)]
    pub max_days: Option<i64>,
    #[serde(default)]
    pub served: Option<bool>,
    #[serde(default)]
    pub reason: Option<String>,
}

/// Requested vs effective vs online vs archive-only history (archive reads are a planned follow-up).
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerActivityHistoryPlan {
    pub requested: DeployerActivityRange,
    pub effective: DeployerActivityRange,
    pub online: DeployerActivityRange,
    #[serde(default)]
    pub archive_only: Option<DeployerActivityRange>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerActivityPlan {
    /// `pro` | `ultra` | `business`.
    pub entitlement: String,
    #[serde(default)]
    pub window_days: Option<i64>,
    pub max_limit: i64,
    pub history: DeployerActivityHistoryPlan,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerActivityWindow {
    #[serde(default)]
    pub since: Option<String>,
    pub until: String,
    #[serde(default)]
    pub max_days: Option<i64>,
    /// Always `event_time`.
    pub applies_to: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerActivityPagination {
    pub limit: i64,
    pub requested_limit: i64,
    pub limit_capped: bool,
    #[serde(default)]
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployerActivityDeployer {
    #[serde(default)]
    pub tier: Option<String>,
    #[serde(default)]
    pub first_deploy_at: Option<String>,
    #[serde(default)]
    pub last_deploy_at: Option<String>,
}

/// ULTRA/BUSINESS only (absent on PRO). Currently `status: not_available`
/// (identity stitching is not released); later fields land in `extra`.
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerActivityIdentity {
    pub status: String,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

/// `GET /deployer-hunter/{wallet}/activity`, PRO+. Feature-flagged
/// server-side (503 `feature_disabled` until enabled).
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerActivityResponse {
    pub wallet: String,
    pub is_deployer: bool,
    #[serde(default)]
    pub deployer: Option<DeployerActivityDeployer>,
    pub plan: DeployerActivityPlan,
    pub window: DeployerActivityWindow,
    pub events: Vec<DeployerActivityEvent>,
    pub pagination: DeployerActivityPagination,
    pub coverage: DeployerActivityCoverage,
    #[serde(default)]
    pub identity: Option<DeployerActivityIdentity>,
}

// Additive response metadata from the pinned API contract. Optional fields on
// their parent response preserve compatibility with older server responses.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum EarlyTransactionVersion {
    Named(String),
    Number(u8),
}

/// Encoded requests, not executed resources; fees remain lossless decimal strings.
#[derive(Debug, Clone, Deserialize)]
pub struct EarlyTransactionConfig {
    pub config_mask: u32,
    pub priority_fee_lamports: Option<String>,
    pub compute_unit_limit: Option<u32>,
    pub loaded_accounts_data_size_limit: Option<u32>,
    pub heap_size: Option<u32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EarlyStreamGuide {
    pub channels: Vec<String>,
    pub subscribe_example: EarlySubscribeExample,
    pub execution_status: String,
    pub note: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EarlySubscribeExample {
    #[serde(rename = "type")]
    pub frame_type: String,
    pub channels: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RanksCompleteness {
    pub ranks_complete: String,
    pub rank_basis: String,
    pub window: Option<RankWindow>,
    pub gaps_overlapping: u64,
    pub open_slots: u64,
    pub gaps_in_open_slots: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RankWindow {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DepthBinsWindow {
    pub from_bin: i64,
    pub to_bin: i64,
    pub slot: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DepthTicksWindow {
    pub from_tick: i64,
    pub to_tick: i64,
    pub slot: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DepthPoolSelection {
    pub largest_known_pool: String,
    pub largest_known_pool_supported: bool,
    pub primary_pool: Option<String>,
    pub routing: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LabelCoverageEntry {
    pub evaluated: bool,
    pub reason: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletFundingCoverage {
    pub state: String,
    pub currently_tracked: bool,
    pub ever_tracked: bool,
    pub address_kind: Option<String>,
    pub limitations: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletHoldingCheck {
    pub mode: String,
    pub source: Option<String>,
    pub verified_at: Option<String>,
    pub verified: u64,
    pub unverified: u64,
    pub held: u64,
    pub partially_reduced: u64,
    pub transferred_or_disposed: u64,
    pub external_inflow: u64,
    pub note: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WalletPositionHolding {
    pub status: String,
    pub onchain_balance: f64,
    pub held_known_amount: f64,
    pub external_inflow_amount: f64,
    pub cost_basis_held_sol: f64,
    pub unrealized_known_sol: Option<f64>,
    pub cost_basis_not_held_sol: f64,
    pub verified_at: String,
    pub source: String,
}

// ─── v0.34: terminal gap fields (2026-10-15) ────────────────────────────────

/// `launches_24h` on [`DeployerTokensResponse`] (opt-in `include_launches_24h`):
/// distinct launches observed in OUR index over a UTC rolling 24 h window.
/// Indexed observations only, not a chain-complete count.
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerLaunches24h {
    #[serde(default)]
    pub window_start: Option<String>,
    #[serde(default)]
    pub window_end: Option<String>,
    /// `None` (never 0) unless `status == "observed"`.
    #[serde(default)]
    pub count: Option<u64>,
    /// `observed` | `source_unavailable` | `over_budget` | `source_incomplete` | `untracked_deployer`.
    pub status: String,
    /// `indexed_observations_only`.
    #[serde(default)]
    pub completeness: Option<String>,
    #[serde(default)]
    pub provenance: Option<String>,
    #[serde(default)]
    pub row_cap_per_source: Option<u64>,
    /// Per-source row counts (`bonded`, `pending`).
    #[serde(default)]
    pub source_rows: Option<HashMap<String, u64>>,
}

/// One wallet's CURRENT balance of a mint, read from chain (every token
/// account of the owner for the mint, either token program). `amount_raw` is
/// a raw u64 **string**; `amount` is the UI-scaled decimal string.
#[derive(Debug, Clone, Deserialize)]
pub struct BalanceNow {
    pub amount_raw: String,
    #[serde(default)]
    pub decimals: Option<i64>,
    #[serde(default)]
    pub amount: Option<String>,
    pub holding: bool,
    #[serde(default)]
    pub token_accounts: Option<u32>,
    #[serde(default)]
    pub slot: Option<i64>,
}

/// Balance-based `held_now` block of a wallet cohort (bundle, bundle clusters,
/// bundle share, dump cluster). Totals are only set when every wallet was read
/// (`complete`); never a partial sum.
#[derive(Debug, Clone, Deserialize)]
pub struct HeldNow {
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub checked_at: Option<String>,
    #[serde(default)]
    pub wallets: Option<u32>,
    #[serde(default)]
    pub verified_wallets: Option<u32>,
    #[serde(default)]
    pub holding_wallets: Option<u32>,
    #[serde(default)]
    pub complete: Option<bool>,
    #[serde(default)]
    pub incomplete_reason: Option<String>,
    #[serde(default)]
    pub slot_min: Option<i64>,
    #[serde(default)]
    pub slot_max: Option<i64>,
    /// Raw u64 sum as a decimal string.
    #[serde(default)]
    pub tokens_held_raw: Option<String>,
    /// UI-scaled decimal string.
    #[serde(default)]
    pub tokens_held: Option<String>,
    /// RATIO in [0, 1] of circulating supply.
    #[serde(default)]
    pub held_pct_of_supply: Option<f64>,
    /// `circulating_supply_raw` or `None`.
    #[serde(default)]
    pub supply_basis: Option<String>,
}

/// Query for [`Token::bundle_with`](crate::api::token::Token::bundle_with).
#[derive(Debug, Clone, Default, Serialize)]
pub struct TokenBundleParams {
    /// PRO+: add `held_now` + per-wallet `balance_now` (current balances).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_balances: Option<bool>,
}

/// Query for [`Alpha::buyer_quality_with`](crate::api::alpha::Alpha::buyer_quality_with).
#[derive(Debug, Clone, Default, Serialize)]
pub struct BuyerQualityParams {
    /// PRO+: add `dump_cluster_held_now`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_balances: Option<bool>,
}

/// One dump-cluster member with its current balance.
#[derive(Debug, Clone, Deserialize)]
pub struct DumpClusterWallet {
    pub wallet: String,
    #[serde(default)]
    pub balance_now: Option<BalanceNow>,
}

/// `dump_cluster_held_now` on [`AlphaBuyerQualityResponse`].
#[derive(Debug, Clone, Deserialize)]
pub struct DumpClusterHeldNow {
    #[serde(default)]
    pub cohort_size: Option<u32>,
    /// Dump-cluster members among the early buyers (= `dump_cluster_count`).
    #[serde(default)]
    pub members: Option<u32>,
    #[serde(default)]
    pub held_now: Option<HeldNow>,
    #[serde(default)]
    pub wallets: Vec<DumpClusterWallet>,
    #[serde(default)]
    pub note: Option<String>,
}

/// Query for [`Alpha::cap_table_with`](crate::api::alpha::Alpha::cap_table_with).
#[derive(Debug, Clone, Default, Serialize)]
pub struct CapTableParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// ULTRA+: read every scored buyer's CURRENT balance (all verified or 503).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verify_current_balances: Option<bool>,
    /// Add `scout_score` per KOL buyer (as of its own first buy).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_scout_scores: Option<bool>,
}

/// Per-buyer `scout_score` on the cap table.
#[derive(Debug, Clone, Deserialize)]
pub struct CapTableScoutScore {
    #[serde(default)]
    pub as_of: Option<String>,
    #[serde(default)]
    pub first_touches_30d: Option<u32>,
    #[serde(default)]
    pub avg_followers_4h: Option<f64>,
    #[serde(default)]
    pub swarm_3plus_pct: Option<f64>,
    #[serde(default)]
    pub swarm_5plus_pct: Option<f64>,
    /// `S` | `A` | `B` | `C`.
    #[serde(default)]
    pub scout_tier: Option<String>,
}

/// `onchain_balance_verification` on [`AlphaCapTableResponse`]. Reads are not
/// pinned to one slot (`slot_min` / `slot_max`).
#[derive(Debug, Clone, Deserialize)]
pub struct CapTableBalanceVerification {
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub checked_at: Option<String>,
    #[serde(default)]
    pub slot_min: Option<i64>,
    #[serde(default)]
    pub slot_max: Option<i64>,
    #[serde(default)]
    pub verified_wallets: Option<u32>,
    #[serde(default)]
    pub complete: Option<bool>,
    #[serde(default)]
    pub verified_still_holding: Option<u32>,
    #[serde(default)]
    pub verified_exited: Option<u32>,
    #[serde(default)]
    pub exited_without_sell: Option<u32>,
    #[serde(default)]
    pub note: Option<String>,
}

/// Query for [`Token::holders_with`](crate::api::token::Token::holders_with).
#[derive(Debug, Clone, Default, Serialize)]
pub struct TokenHoldersParams {
    /// Opt in (TR-07) to per-holder `wallet_flags` + top-level `wallet_flags_meta`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_wallet_flags: Option<bool>,
}

/// Per-label evaluation state: `evaluated = false` means insufficient
/// evidence, NOT a verified negative.
#[derive(Debug, Clone, Deserialize)]
pub struct WalletFlagLabelCoverage {
    pub evaluated: bool,
    #[serde(default)]
    pub reason: Option<String>,
}

/// Per-holder `wallet_flags` (opt-in `include_wallet_flags`). A `false` with
/// `label_coverage[label].evaluated == false` is not a verified negative.
#[derive(Debug, Clone, Deserialize)]
pub struct HolderWalletFlags {
    #[serde(default)]
    pub is_sniper: Option<bool>,
    #[serde(default)]
    pub is_bundler: Option<bool>,
    #[serde(default)]
    pub is_dumper: Option<bool>,
    #[serde(default)]
    pub is_kol: Option<bool>,
    #[serde(default)]
    pub is_alpha_tracked: Option<bool>,
    #[serde(default)]
    pub is_bot_high_confidence: Option<bool>,
    #[serde(default)]
    pub label_coverage: Option<HashMap<String, WalletFlagLabelCoverage>>,
}

/// Top-level `wallet_flags_meta` (opt-in `include_wallet_flags`).
#[derive(Debug, Clone, Deserialize)]
pub struct WalletFlagsMeta {
    /// `available` | `partial` | `unavailable`.
    pub status: String,
    #[serde(default)]
    pub rule_version: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

/// Query for [`Kol::token_trades`](crate::api::kol::Kol::token_trades).
#[derive(Debug, Clone, Default, Serialize)]
pub struct KolTokenTradesParams {
    /// 1–200 (default 100); BASIC is clamped to 20.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// `buy` | `sell`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// ISO 8601; only trades strictly after this time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// `next_cursor` from the previous page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Only this KOL wallet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kol: Option<String>,
}

/// One stored KOL trade on a token.
#[derive(Debug, Clone, Deserialize)]
pub struct KolTokenTrade {
    pub id: String,
    #[serde(default)]
    pub kol_name: Option<String>,
    #[serde(default)]
    pub kol_twitter: Option<String>,
    pub wallet: String,
    /// `buy` | `sell`.
    pub action: String,
    #[serde(default)]
    pub sol_amount: Option<f64>,
    #[serde(default)]
    pub token_amount: Option<f64>,
    #[serde(default)]
    pub price_usd_at_trade: Option<f64>,
    #[serde(default)]
    pub market_cap_usd_at_trade: Option<f64>,
    #[serde(default)]
    pub tx_signature: Option<String>,
    pub traded_at: String,
}

/// `GET /kol/tokens/{mint}/trades` — every stored KOL trade on one token,
/// newest first, keyset paged.
#[derive(Debug, Clone, Deserialize)]
pub struct KolTokenTradesResponse {
    pub token_mint: String,
    #[serde(default)]
    pub trades: Vec<KolTokenTrade>,
    pub count: u32,
    /// Distinct KOL addresses on this page.
    #[serde(default)]
    pub kols_on_page: Option<u32>,
    #[serde(default)]
    pub next_cursor: Option<String>,
    /// Exact (limit + 1 probe).
    pub has_more: bool,
    #[serde(default)]
    pub note: Option<String>,
}

/// Query for [`Token::bundle_share`](crate::api::token::Token::bundle_share).
#[derive(Debug, Clone, Default, Serialize)]
pub struct TokenBundleShareParams {
    /// `1h` | `6h` | `24h` (default): which later clusters to include.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<String>,
    /// 3–20 (default 3).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_wallets: Option<u32>,
}

/// Wallet counts behind [`TokenBundleShareResponse`].
#[derive(Debug, Clone, Deserialize)]
pub struct BundleShareWallets {
    #[serde(default)]
    pub total: Option<u32>,
    #[serde(default)]
    pub launch_cohort_wallets: Option<u32>,
    #[serde(default)]
    pub cluster_wallets: Option<u32>,
    #[serde(default)]
    pub overlap: Option<u32>,
    #[serde(default)]
    pub clusters_counted: Option<u32>,
    #[serde(default)]
    pub verified: Option<u32>,
    #[serde(default)]
    pub holding: Option<u32>,
    #[serde(default)]
    pub max: Option<u32>,
}

/// `GET /tokens/{mint}/bundle-share` (PRO+) — ONE figure: share of supply
/// held now by every bundle wallet (launch cohort ∪ clusters), cached 30 s.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenBundleShareResponse {
    pub mint: String,
    #[serde(default)]
    pub window: Option<String>,
    #[serde(default)]
    pub min_wallets: Option<u32>,
    /// RATIO in [0, 1]. `None` unless every wallet was read (see
    /// `held_now.incomplete_reason`); never a partial sum.
    #[serde(default)]
    pub bundled_pct_of_supply_now: Option<f64>,
    /// `launch_and_clusters` | `launch_cohort_only`.
    #[serde(default)]
    pub scope: Option<String>,
    /// `ok` | `unavailable` | `timeout` | `error`.
    #[serde(default)]
    pub clusters_status: Option<String>,
    #[serde(default)]
    pub wallets: Option<BundleShareWallets>,
    #[serde(default)]
    pub held_now: Option<HeldNow>,
    #[serde(default)]
    pub as_of: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
    /// `same_slot_heuristic` | `same_block_heuristic`.
    #[serde(default)]
    pub bundled_pct_basis: Option<String>,
    /// RATIO in [0, 1]: the strict measure, a proven lower bound.
    #[serde(default)]
    pub strict_bundle_pct_of_supply_now: Option<f64>,
    #[serde(default)]
    pub strict_bundle: Option<StrictBundle>,
    /// True only when every cluster in the window was read.
    #[serde(default)]
    pub clusters_complete: Option<bool>,
    #[serde(default)]
    pub clusters_limit: Option<u32>,
    #[serde(default)]
    pub wallet_set: Option<BundleWalletSet>,
    /// `per_wallet` | `census` | `none`.
    #[serde(default)]
    pub balance_method: Option<String>,
}

/// Query for [`Token::bundles`](crate::api::token::Token::bundles).
#[derive(Debug, Clone, Default, Serialize)]
pub struct TokenBundlesParams {
    /// `1h` | `6h` | `24h` (default).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<String>,
    /// 3–20 (default 3): minimum distinct buyers in one slot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_wallets: Option<u32>,
    /// 1–100 (default 50).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Add `held_now` to the 3 most recent clusters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_balances: Option<bool>,
}

/// `summary` on [`TokenBundlesResponse`].
#[derive(Debug, Clone, Deserialize)]
pub struct BundleClustersSummary {
    #[serde(default)]
    pub cluster_count: Option<u32>,
    #[serde(default)]
    pub launch_clusters: Option<u32>,
    #[serde(default)]
    pub later_clusters: Option<u32>,
    #[serde(default)]
    pub latest_cluster_at: Option<String>,
    #[serde(default)]
    pub largest_cluster_wallets: Option<u32>,
    /// Window baseline (active units, buys, buys per active unit); `None` when
    /// no cluster was found.
    #[serde(default)]
    pub baseline: Option<serde_json::Value>,
}

/// What a cluster's wallets have SOLD of the token since the cluster.
#[derive(Debug, Clone, Deserialize)]
pub struct BundleClusterExit {
    pub cluster_id: i64,
    #[serde(default)]
    pub followed_until: Option<String>,
    #[serde(default)]
    pub wallets_tracked: Option<u32>,
    #[serde(default)]
    pub wallets_sold: Option<u32>,
    /// Sold >= 99 % of their cluster buy.
    #[serde(default)]
    pub wallets_exited: Option<u32>,
    #[serde(default)]
    pub bought_tokens: Option<f64>,
    #[serde(default)]
    pub sold_tokens: Option<f64>,
    /// 0..1.
    #[serde(default)]
    pub sold_pct: Option<f64>,
    #[serde(default)]
    pub realized_sol: Option<f64>,
    #[serde(default)]
    pub last_sell_at: Option<String>,
}

/// One coordinated buy cluster (≥ `min_wallets` distinct buyers in one slot).
/// Evidence, not a verdict.
#[derive(Debug, Clone, Deserialize)]
pub struct BundleCluster {
    pub slot: i64,
    #[serde(default)]
    pub atomic_txs: u32,
    #[serde(default)]
    pub sol_volume: Option<f64>,
    #[serde(default)]
    pub token_volume: Option<f64>,
    pub at: String,
    #[serde(default)]
    pub minutes_after_launch: Option<f64>,
    /// `launch` | `later` | `unknown`.
    pub phase: String,
    pub wallet_count: u32,
    /// Buyers with no earlier buy of this token.
    #[serde(default)]
    pub new_wallets: u32,
    /// At most 50.
    #[serde(default)]
    pub wallets: Vec<String>,
    /// Only with `include_balances = true`, on the 3 most recent clusters.
    #[serde(default)]
    pub held_now: Option<HeldNow>,
    /// `None` = not followed by the exit ledger.
    #[serde(default)]
    pub exit: Option<BundleClusterExit>,
}

/// `GET /tokens/{mint}/bundles` (PRO+) — every coordinated buy cluster in the
/// window, launch AND later.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenBundlesResponse {
    pub mint: String,
    #[serde(default)]
    pub window: Option<String>,
    #[serde(default)]
    pub min_wallets: Option<u32>,
    #[serde(default)]
    pub launch_at: Option<String>,
    #[serde(default)]
    pub summary: Option<BundleClustersSummary>,
    #[serde(default)]
    pub clusters: Vec<BundleCluster>,
    /// Only with `include_balances = true`.
    #[serde(default)]
    pub held_now_clusters: Option<u32>,
    /// `ok` | `unavailable` | `error`.
    #[serde(default)]
    pub exit_tracking: Option<String>,
    #[serde(default)]
    pub exit_note: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

// ── 2026-12-06 contract sync (#1747) ──

/// `data_contract`: which data state an answer reflects (`source_as_of` = newest
/// source observation, `ingest_watermark` = how far our writer has committed),
/// each with an evidence class (`verified` | `inferred` | `unknown`).
#[derive(Debug, Clone, Deserialize)]
pub struct DataContract {
    /// e.g. `sol-token-trades.v1`, `sol-holders.v1`, `sol-wallet-pnl.v1`, `sol-kol-feed.v1`, `sol-token.v1`, `sol-deployer.v1`.
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub assembled_at: Option<String>,
    #[serde(default)]
    pub source_as_of: Option<String>,
    #[serde(default)]
    pub source_as_of_evidence: Option<String>,
    #[serde(default)]
    pub source_as_of_basis: Option<String>,
    #[serde(default)]
    pub source_cursor: Option<DataContractCursor>,
    #[serde(default)]
    pub ingest_watermark: Option<DataContractIngestWatermark>,
    /// `measured` | `stale` | `unmeasured` | `not_applicable`.
    #[serde(default)]
    pub ingest_watermark_status: Option<String>,
    #[serde(default)]
    pub ingest_watermark_evidence: Option<String>,
    #[serde(default)]
    pub ingest_note: Option<String>,
    /// `{ name, version }`.
    #[serde(default)]
    pub method: Option<serde_json::Value>,
    /// Price source / age / staleness facts behind the answer.
    #[serde(default)]
    pub coverage: Option<serde_json::Value>,
    #[serde(default)]
    pub evidence: Option<serde_json::Value>,
}

/// Source position behind [`DataContract::source_cursor`].
#[derive(Debug, Clone, Deserialize)]
pub struct DataContractCursor {
    #[serde(default)]
    pub position: Option<i64>,
    /// `slot` | `block`.
    #[serde(default)]
    pub unit: Option<String>,
}

/// Writer checkpoint behind [`DataContract::ingest_watermark`].
#[derive(Debug, Clone, Deserialize)]
pub struct DataContractIngestWatermark {
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub collector: Option<String>,
    #[serde(default)]
    pub stream: Option<String>,
    #[serde(default)]
    pub position: Option<i64>,
    #[serde(default)]
    pub position_unit: Option<String>,
    #[serde(default)]
    pub position_time: Option<String>,
    #[serde(default)]
    pub recorded_at: Option<String>,
    #[serde(default)]
    pub recorded_age_seconds: Option<i64>,
    #[serde(default)]
    pub semantics: Option<String>,
    #[serde(default)]
    pub fresh_within_seconds: Option<i64>,
    #[serde(default)]
    pub writer_state: Option<serde_json::Value>,
}

/// `flow_24h` on `GET /token/{mint}?include=flow_24h` (ULTRA+): 24 h organic
/// buy/sell split from the 1-minute candle tape.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenFlow24h {
    /// `ok` | `no_candles` | `incomplete` | `unavailable`.
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub window_from: Option<String>,
    #[serde(default)]
    pub window_to: Option<String>,
    #[serde(default)]
    pub buy_volume_usd: Option<f64>,
    #[serde(default)]
    pub sell_volume_usd: Option<f64>,
    #[serde(default)]
    pub net_flow_usd: Option<f64>,
    /// MEV volume, separate and not side-split.
    #[serde(default)]
    pub mev_volume_usd: Option<f64>,
    #[serde(default)]
    pub buys: Option<u64>,
    #[serde(default)]
    pub sells: Option<u64>,
    #[serde(default)]
    pub candle_hours: Option<u32>,
}

/// `upgrade_hint`: present only when your tier withheld rows the next tier would disclose.
#[derive(Debug, Clone, Deserialize)]
pub struct UpgradeHint {
    #[serde(default)]
    pub feature: Option<String>,
    /// `ULTRA` | `BUSINESS`.
    #[serde(default)]
    pub tier: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub checkout: Option<String>,
}

/// `strict_bundle` on `GET /tokens/{mint}/bundle-share`: how the strict,
/// proven-lower-bound measure was computed.
#[derive(Debug, Clone, Deserialize)]
pub struct StrictBundle {
    #[serde(default)]
    pub definition: Option<String>,
    /// `proven_lower_bound`.
    #[serde(default)]
    pub basis: Option<String>,
    #[serde(default)]
    pub funding_evidence_since: Option<String>,
    /// `ok` | `unavailable` | `timeout` | `error` | `not_supported`.
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub complete: Option<bool>,
    #[serde(default)]
    pub incomplete_reason: Option<String>,
    #[serde(default)]
    pub wallets: Option<serde_json::Value>,
    #[serde(default)]
    pub evidence: Option<serde_json::Value>,
    #[serde(default)]
    pub funding_context: Option<serde_json::Value>,
    /// Raw token units as a decimal string.
    #[serde(default)]
    pub tokens_held_raw: Option<String>,
    /// RATIO in [0, 1].
    #[serde(default)]
    pub held_pct_of_supply: Option<f64>,
    #[serde(default)]
    pub note: Option<String>,
}

/// `wallet_set` on `GET /tokens/{mint}/bundle-share`: where the bundle wallet set came from.
#[derive(Debug, Clone, Deserialize)]
pub struct BundleWalletSet {
    /// `token_bundle_wallet_set` | `token_bundle_clusters`.
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub wallet_cap: Option<u32>,
    /// `clusters_truncated` | `cluster_wallets_truncated` | `wallet_set_truncated`.
    #[serde(default)]
    pub incomplete_reason: Option<String>,
    #[serde(default)]
    pub active_slots: Option<u32>,
}

/// `committed` on `GET /tokens/{mint}/trades?order=committed`: the bounds of this page.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenTradesCommitted {
    #[serde(default)]
    pub horizon_at: Option<String>,
    #[serde(default)]
    pub horizon_lag_ms: Option<i64>,
    /// `settle` | `open_writer` | `coverage_unknown`.
    #[serde(default)]
    pub horizon_reason: Option<String>,
    #[serde(default)]
    pub horizon_detail: Option<String>,
    /// `ok` | `stalled` | `horizon_unavailable`.
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub settle_s: Option<i64>,
    #[serde(default)]
    pub lookback_s: Option<i64>,
    #[serde(default)]
    pub max_catchup_s: Option<i64>,
    #[serde(default)]
    pub block_time_from: Option<i64>,
    #[serde(default)]
    pub late_threshold_ms: Option<i64>,
    #[serde(default)]
    pub dedupe_key: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

/// Server-side push result of an inbox signal (WS write or webhook 2xx), never
/// proof that your client received it.
#[derive(Debug, Clone, Deserialize)]
pub struct SignalInboxDelivery {
    #[serde(default)]
    pub pushed: Option<bool>,
    /// `ws_not_connected` | `ws_not_subscribed` | `ws_replay_dropped` | `ws_failed` | `webhook_no_secret` | `webhook_failed`.
    #[serde(default)]
    pub push_error: Option<String>,
}

/// One signal in the inbox. Deduplicate on `delivery_id` (delivery is at least once).
#[derive(Debug, Clone, Deserialize)]
pub struct SignalInboxItem {
    /// `<product>:<id>`; the same key as on the WS frame and the webhook.
    pub delivery_id: String,
    /// Numeric signal row id, as on the WS frame.
    #[serde(default)]
    pub signal_id: Option<i64>,
    /// `coordination` | `copytrade` | `rhc_coordination` | `rhc_copytrade`.
    #[serde(default)]
    pub product: Option<String>,
    /// UTC, microsecond precision.
    #[serde(default)]
    pub fired_at: Option<String>,
    /// Coordination products: the rule id.
    #[serde(default)]
    pub rule_id: Option<String>,
    /// Copy-trade products: the subscription id.
    #[serde(default)]
    pub subscription_id: Option<String>,
    #[serde(default)]
    pub delivery: Option<SignalInboxDelivery>,
    /// The signal row's own fields (same as the WS frame / webhook payload).
    #[serde(default)]
    pub data: Option<serde_json::Value>,
}

/// `GET /signals/inbox` (PRO+): your rule signals in one ordered, resumable feed.
#[derive(Debug, Clone, Deserialize)]
pub struct SignalInboxResponse {
    #[serde(default)]
    pub products: Vec<String>,
    #[serde(default)]
    pub scope: Option<String>,
    #[serde(default)]
    pub signals: Vec<SignalInboxItem>,
    #[serde(default)]
    pub next_cursor: Option<String>,
    /// Exact: true only when another row exists after this page.
    #[serde(default)]
    pub has_more: Option<bool>,
    #[serde(default)]
    pub acked_cursor: Option<String>,
    /// Per product (coordination 30, copytrade 7, rhc_coordination 30, rhc_copytrade 7 days).
    #[serde(default)]
    pub retention_days: Option<HashMap<String, Option<i64>>>,
    #[serde(default)]
    pub retained_from: Option<String>,
    /// The window starts before what a selected product still keeps.
    #[serde(default)]
    pub start_before_retention: Option<bool>,
}

/// Query for [`Signals::inbox`](crate::api::signals::Signals::inbox). Unset fields are omitted.
#[derive(Debug, Clone, Default, Serialize)]
pub struct SignalInboxParams {
    /// Comma list of `coordination`, `copytrade`, `rhc_coordination`, `rhc_copytrade` (default all four). The ack scope is this set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<String>,
    /// `next_cursor` of a previous page (bound to its product set), or `acked` to resume from your acknowledged position.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// ISO 8601 start without a cursor (default 7 days ago). Not combinable with `cursor`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// 1-500 (default 100).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// Body for [`Signals::ack_inbox`](crate::api::signals::Signals::ack_inbox).
#[derive(Debug, Clone, Default, Serialize)]
pub struct SignalInboxAckRequest {
    /// A `next_cursor` from `GET /signals/inbox`.
    pub cursor: String,
    /// Optional; the scope is the cursor's own product set, a different set is refused.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<Vec<String>>,
}

/// `POST /signals/inbox/ack` (PRO+). Monotonic: an older or equal cursor
/// changes nothing (`advanced: false`).
#[derive(Debug, Clone, Deserialize)]
pub struct SignalInboxAckResponse {
    #[serde(default)]
    pub scope: Option<String>,
    #[serde(default)]
    pub advanced: Option<bool>,
    /// Signals newly covered by this call.
    #[serde(default)]
    pub acked_now: Option<u64>,
    #[serde(default)]
    pub acked_cursor: Option<String>,
}

/// Every stored trade of the token in one insider-flow window.
#[derive(Debug, Clone, Deserialize)]
pub struct InsiderFlowMarket {
    #[serde(default)]
    pub buy_trades: Option<u64>,
    #[serde(default)]
    pub sell_trades: Option<u64>,
    #[serde(default)]
    pub buy_sol: Option<f64>,
    #[serde(default)]
    pub sell_sol: Option<f64>,
    #[serde(default)]
    pub unpriced_trades: Option<u64>,
}

/// One cohort (or the deduplicated `insiders` union) inside one window.
/// Null amounts are unproven, never 0 (see `null_reasons`).
#[derive(Debug, Clone, Deserialize)]
pub struct InsiderFlowCohortFlow {
    #[serde(default)]
    pub wallets_trading: Option<u64>,
    #[serde(default)]
    pub wallets_selling: Option<u64>,
    #[serde(default)]
    pub buy_trades: Option<u64>,
    #[serde(default)]
    pub sell_trades: Option<u64>,
    /// Proven SOL spent on buys (unpriced trades excluded).
    #[serde(default)]
    pub buy_sol: Option<f64>,
    /// Proven SOL received from sells.
    #[serde(default)]
    pub sell_sol: Option<f64>,
    /// Tokens sold (UI units).
    #[serde(default)]
    pub sell_tokens: Option<f64>,
    #[serde(default)]
    pub unpriced_trades: Option<u64>,
    /// `complete` | `partial`.
    #[serde(default)]
    pub amounts: Option<String>,
    /// sell_sol - buy_sol; positive = net selling.
    #[serde(default)]
    pub net_sell_sol: Option<f64>,
    #[serde(default)]
    pub net_sell_usd: Option<f64>,
    /// PERCENT of every proven buy in the window.
    #[serde(default)]
    pub net_sell_pct_of_buy_volume: Option<f64>,
    /// PERCENT of the token's liquidity_usd.
    #[serde(default)]
    pub net_sell_pct_of_liquidity: Option<f64>,
    #[serde(default)]
    pub null_reasons: Option<HashMap<String, String>>,
}

/// Per-cohort flows; a wallet can sit in several cohorts.
#[derive(Debug, Clone, Deserialize)]
pub struct InsiderFlowByCohort {
    #[serde(default)]
    pub creator: Option<InsiderFlowCohortFlow>,
    #[serde(default)]
    pub early_buyers: Option<InsiderFlowCohortFlow>,
    #[serde(default)]
    pub bundlers: Option<InsiderFlowCohortFlow>,
    #[serde(default)]
    pub kols: Option<InsiderFlowCohortFlow>,
}

/// One insider-flow window (`5m` or `15m`), ending at `as_of`.
#[derive(Debug, Clone, Deserialize)]
pub struct InsiderFlowWindow {
    #[serde(default)]
    pub from: Option<String>,
    #[serde(default)]
    pub to: Option<String>,
    #[serde(default)]
    pub seconds: Option<u32>,
    /// `ok` | `no_trades` | `gap_overlap` | `gap_unverified` | `not_captured` | `capture_unverified`.
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub market: Option<InsiderFlowMarket>,
    /// Each wallet counted once.
    #[serde(default)]
    pub insiders: Option<InsiderFlowCohortFlow>,
    #[serde(default)]
    pub by_cohort: Option<InsiderFlowByCohort>,
}

/// Liquidity reference for the insider-flow ratios.
#[derive(Debug, Clone, Deserialize)]
pub struct InsiderFlowLiquidity {
    #[serde(default)]
    pub liquidity_usd: Option<f64>,
    #[serde(default)]
    pub updated_at: Option<String>,
    /// `ok` | `unknown` | `stale` | `no_primary_pool`.
    #[serde(default)]
    pub status: Option<String>,
}

/// SOL/USD reference for the insider-flow USD figures.
#[derive(Debug, Clone, Deserialize)]
pub struct InsiderFlowSolUsd {
    #[serde(default)]
    pub price: Option<f64>,
    #[serde(default)]
    pub source: Option<String>,
    /// `ok` | `unavailable`.
    #[serde(default)]
    pub status: Option<String>,
}

/// `GET /tokens/{mint}/insider-flow` (PRO+, cached 15 s): net SOL selling by
/// the creator, early buyers, bundlers and KOLs over 5 and 15 minutes.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenInsiderFlowResponse {
    pub mint: String,
    #[serde(default)]
    pub as_of: Option<String>,
    #[serde(default)]
    pub rule_version: Option<String>,
    /// `ingest_clock`.
    #[serde(default)]
    pub time_basis: Option<String>,
    /// Keys `5m` and `15m`.
    #[serde(default)]
    pub windows: HashMap<String, InsiderFlowWindow>,
    /// Per cohort status: creator (`known` | `platform_signer` | `not_recorded`), early_buyers, bundlers, kols.
    #[serde(default)]
    pub cohorts: Option<serde_json::Value>,
    /// Per window `{ status, overlapping }` plus `capture`.
    #[serde(default)]
    pub completeness: Option<serde_json::Value>,
    #[serde(default)]
    pub liquidity: Option<InsiderFlowLiquidity>,
    #[serde(default)]
    pub sol_usd: Option<InsiderFlowSolUsd>,
    #[serde(default)]
    pub coverage: Option<TokenTradesCoverage>,
    #[serde(default)]
    pub note: Option<String>,
}

/// Query for [`Wallet::pnl_with`](crate::api::wallet::Wallet::pnl_with).
#[derive(Debug, Clone, Default, Serialize)]
pub struct WalletPnlParams {
    /// `full` (default, whole 90-day window) | `recent` (most recent trades within the 3-second budget, at most 10,000).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
}

/// One early-buyer token on `GET /alpha/{wallet}`.
#[derive(Debug, Clone, Deserialize)]
pub struct AlphaWalletToken {
    pub token_mint: String,
    #[serde(default)]
    pub rank: Option<u32>,
    /// `None` = unknown (see `first_buy_sol_status`), never 0.
    #[serde(default)]
    pub first_buy_sol: Option<f64>,
    /// `measured` | `unknown_consideration`.
    #[serde(default)]
    pub first_buy_sol_status: Option<String>,
    #[serde(default)]
    pub first_buy_at: Option<String>,
    #[serde(default)]
    pub total_sol_bought: Option<f64>,
    #[serde(default)]
    pub total_sol_sold: Option<f64>,
    /// `None` = realization unknown (an unattributed sell), never 0.
    #[serde(default)]
    pub realized_pnl_sol: Option<f64>,
    #[serde(default)]
    pub buy_count: Option<u32>,
    #[serde(default)]
    pub sell_count: Option<u32>,
    /// `win` | `loss` | `open` | `unknown`.
    #[serde(default)]
    pub result: Option<String>,
}

// ─── Position watch: WS `position:warnings` (PRO+, both chains, live since 2026-12-09) ───

/// WebSocket channel name of the position watch: put it in the `channels` of a
/// subscribe frame together with [`PositionWarningsFilters`] as `filters`.
pub const POSITION_WARNINGS_CHANNEL: &str = "position:warnings";
/// Event name of a warning frame on [`POSITION_WARNINGS_CHANNEL`]; its `data`
/// deserializes into [`PositionWarningEvent`].
pub const POSITION_WARNING_EVENT: &str = "position:warning";
/// Event name of the status frame sent after each subscribe on
/// [`POSITION_WARNINGS_CHANNEL`]; its `data` deserializes into
/// [`PositionStatusEvent`].
pub const POSITION_STATUS_EVENT: &str = "position:status";

/// Warning kinds on `position:warnings`.
///
/// Emitted today: `bundle_exit`, `kol_sell`, `unlock_available`.
/// `liquidity_removed` and `dev_sell` are typed ahead of activation and are
/// NOT YET EMITTED (built, server flags off; ULTRA+ when they ship). More kinds
/// can be added: an unknown kind deserializes as [`PositionWarningType::Other`]
/// instead of failing.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum PositionWarningType {
    BundleExit,
    KolSell,
    UnlockAvailable,
    /// NOT YET EMITTED (server flag off). ULTRA+ when activated.
    LiquidityRemoved,
    /// NOT YET EMITTED (server flag off). ULTRA+ when activated.
    DevSell,
    /// A kind this crate version does not know yet.
    #[serde(other)]
    Other,
}

/// Severity of a [`PositionWarningEvent`].
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum PositionWarningSeverity {
    High,
    Medium,
    Low,
    #[serde(other)]
    Other,
}

/// Chain of a warning or status source: `solana` or `robinhood`.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum PositionWarningChain {
    Solana,
    Robinhood,
    #[serde(other)]
    Other,
}

/// Subscribe filters for `position:warnings`: at least one list is REQUIRED.
/// Both count toward ONE union per connection (PRO 25 / ULTRA 100 / BUSINESS
/// 250 tokens). Unset fields are omitted.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PositionWarningsFilters {
    /// Solana mints.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mints: Option<Vec<String>>,
    /// Robinhood Chain token addresses (lowercased by the server).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub addresses: Option<Vec<String>>,
}

/// Where a warning came from: the source channel, event and frame id.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PositionWarningSource {
    pub channel: String,
    pub event: String,
    pub id: String,
}

/// `bundle_exit`: the token's bundle cluster sold 25 / 50 / 90 / 100 % of its
/// cluster buy. Severity high at 90 % or more, medium at 50 %, else low.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct PositionWarningBundleExitDetail {
    #[serde(default)]
    pub cluster_id: Option<i64>,
    #[serde(default)]
    pub threshold_pct: Option<f64>,
    /// A FRACTION 0..1 (not a percentage).
    #[serde(default)]
    pub sold_fraction: Option<f64>,
    #[serde(default)]
    pub wallet_count: Option<i64>,
}

/// `kol_sell` (Solana): a tracked KOL sold the token. Severity medium.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct PositionWarningKolSellSolanaDetail {
    #[serde(default)]
    pub wallet: Option<String>,
    #[serde(default)]
    pub kol_name: Option<String>,
    #[serde(default)]
    pub sol_amount: Option<f64>,
    #[serde(default)]
    pub tx_signature: Option<String>,
}

/// `kol_sell` (Robinhood Chain): a tracked KOL sold the token. Severity medium.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct PositionWarningKolSellRhcDetail {
    #[serde(default)]
    pub wallet: Option<String>,
    #[serde(default)]
    pub eth_amount: Option<f64>,
    #[serde(default)]
    pub tx_hash: Option<String>,
    #[serde(default)]
    pub log_index: Option<i64>,
}

/// `unlock_available` (Solana): a lock / vesting tranche became claimable per
/// its schedule (NOT claimed). Severity medium.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct PositionWarningUnlockSolanaDetail {
    #[serde(default)]
    pub lock_account: Option<String>,
    #[serde(default)]
    pub program: Option<String>,
    #[serde(default)]
    pub unlock_at: Option<String>,
    /// Base units, decimal string.
    #[serde(default)]
    pub amount_raw: Option<String>,
    #[serde(default)]
    pub locked_amount_raw: Option<String>,
    #[serde(default)]
    pub decimals: Option<i64>,
}

/// `unlock_available` (Robinhood Chain): claimable per the schedule, NOT
/// claimed. Severity medium.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct PositionWarningUnlockRhcDetail {
    #[serde(default)]
    pub lock_id: Option<String>,
    #[serde(default)]
    pub family: Option<String>,
    #[serde(default)]
    pub unlock_at: Option<String>,
    /// Base units, decimal string.
    #[serde(default)]
    pub amount_raw: Option<String>,
    #[serde(default)]
    pub subject: Option<String>,
}

/// Basis of [`PositionWarningLiquidityRemovedDetail::share_removed`].
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum LiquidityShareBasis {
    Reserves,
    ActiveLiquidity,
    #[serde(other)]
    Other,
}

/// Where a Solana concentrated-pool active-liquidity share was read.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum LiquidityShareSource {
    PoolEvent,
    PostTxPoolState,
    #[serde(other)]
    Other,
}

/// `liquidity_removed`: NOT YET EMITTED (server flag off). A material removal
/// (at least 25 % of the pool's reserves or ACTIVE liquidity) from a proven
/// pool. Severity high at 75 % or more, medium at 50 %, else low. The field
/// set differs per chain; every field may be absent or null.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct PositionWarningLiquidityRemovedDetail {
    #[serde(default)]
    pub dex: Option<String>,
    #[serde(default)]
    pub pool: Option<String>,
    #[serde(default)]
    pub provider: Option<String>,
    /// Share of the pool removed, 0..1.
    #[serde(default)]
    pub share_removed: Option<f64>,
    #[serde(default)]
    pub share_basis: Option<LiquidityShareBasis>,
    // Robinhood Chain
    #[serde(default)]
    pub liquidity_delta: Option<String>,
    #[serde(default)]
    pub block_number: Option<i64>,
    #[serde(default)]
    pub tx_hash: Option<String>,
    #[serde(default)]
    pub log_index: Option<i64>,
    // Solana
    #[serde(default)]
    pub token_amount_raw: Option<String>,
    #[serde(default)]
    pub token_share_removed: Option<f64>,
    #[serde(default)]
    pub quote_mint: Option<String>,
    #[serde(default)]
    pub quote_amount_raw: Option<String>,
    #[serde(default)]
    pub instruction: Option<String>,
    #[serde(default)]
    pub signature: Option<String>,
    #[serde(default)]
    pub slot: Option<i64>,
    // Solana concentrated pools (share_basis "active_liquidity")
    #[serde(default)]
    pub share_source: Option<LiquidityShareSource>,
    #[serde(default)]
    pub tick_current: Option<i64>,
    #[serde(default)]
    pub active_liquidity_removed_raw: Option<String>,
    #[serde(default)]
    pub active_liquidity_before_raw: Option<String>,
}

/// `dev_sell`: NOT YET EMITTED (server flag off). The token's proven developer
/// wallet sold it. Severity high at 5 % of supply or more, medium at 1 %, else
/// low; medium when the supply share is unknown. Robinhood Chain: decimals, ui
/// amount and supply share are null.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct PositionWarningDevSellDetail {
    #[serde(default)]
    pub deployer_wallet: Option<String>,
    #[serde(default)]
    pub signature: Option<String>,
    #[serde(default)]
    pub slot: Option<i64>,
    /// Base units, decimal string.
    #[serde(default)]
    pub token_amount_raw: Option<String>,
    #[serde(default)]
    pub token_decimals: Option<i64>,
    #[serde(default)]
    pub token_amount: Option<f64>,
    #[serde(default)]
    pub quote_amount: Option<f64>,
    #[serde(default)]
    pub quote_mint: Option<String>,
    #[serde(default)]
    pub venue: Option<String>,
    /// Percent units (5 = 5 %); `None` = unknown.
    #[serde(default)]
    pub supply_pct: Option<f64>,
}

/// The `detail` of a [`PositionWarningEvent`], typed by its `type` and `chain`
/// (see [`PositionWarningEvent::typed_detail`]). An unknown kind, chain or a
/// detail that does not match its kind is kept as raw JSON in
/// [`PositionWarningDetail::Unknown`], never an error.
#[derive(Debug, Clone, PartialEq)]
pub enum PositionWarningDetail {
    BundleExit(PositionWarningBundleExitDetail),
    KolSellSolana(PositionWarningKolSellSolanaDetail),
    KolSellRhc(PositionWarningKolSellRhcDetail),
    UnlockSolana(PositionWarningUnlockSolanaDetail),
    UnlockRhc(PositionWarningUnlockRhcDetail),
    /// NOT YET EMITTED (server flag off).
    LiquidityRemoved(PositionWarningLiquidityRemovedDetail),
    /// NOT YET EMITTED (server flag off).
    DevSell(PositionWarningDevSellDetail),
    Unknown(serde_json::Value),
}

/// `data` of a `position:warning` frame on `position:warnings` (PRO+, both
/// chains). Live only: warnings missed during a disconnect are not replayed.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PositionWarningEvent {
    /// Stable `pw1:<source event type>:<source frame id>`, the same on a
    /// recovered source event. Dedupe on it.
    pub id: String,
    #[serde(rename = "type")]
    pub r#type: PositionWarningType,
    pub chain: PositionWarningChain,
    /// Solana mint, or lowercased Robinhood Chain address.
    pub token: String,
    pub severity: PositionWarningSeverity,
    #[serde(default)]
    pub observed_at: Option<String>,
    pub source: PositionWarningSource,
    /// Per-kind detail as raw JSON; [`typed_detail`](Self::typed_detail)
    /// returns it typed.
    #[serde(default)]
    pub detail: serde_json::Value,
}

impl PositionWarningEvent {
    /// The `detail` typed by `type` and `chain`. Falls back to
    /// [`PositionWarningDetail::Unknown`] for an unknown kind or chain, or a
    /// detail that does not deserialize, so new server kinds never fail here.
    pub fn typed_detail(&self) -> PositionWarningDetail {
        fn parse<T: serde::de::DeserializeOwned>(
            v: &serde_json::Value,
            wrap: fn(T) -> PositionWarningDetail,
        ) -> PositionWarningDetail {
            match serde_json::from_value::<T>(v.clone()) {
                Ok(d) => wrap(d),
                Err(_) => PositionWarningDetail::Unknown(v.clone()),
            }
        }
        let d = &self.detail;
        match (self.r#type, self.chain) {
            (PositionWarningType::BundleExit, _) => parse(d, PositionWarningDetail::BundleExit),
            (PositionWarningType::KolSell, PositionWarningChain::Solana) => {
                parse(d, PositionWarningDetail::KolSellSolana)
            }
            (PositionWarningType::KolSell, PositionWarningChain::Robinhood) => {
                parse(d, PositionWarningDetail::KolSellRhc)
            }
            (PositionWarningType::UnlockAvailable, PositionWarningChain::Solana) => {
                parse(d, PositionWarningDetail::UnlockSolana)
            }
            (PositionWarningType::UnlockAvailable, PositionWarningChain::Robinhood) => {
                parse(d, PositionWarningDetail::UnlockRhc)
            }
            (PositionWarningType::LiquidityRemoved, _) => {
                parse(d, PositionWarningDetail::LiquidityRemoved)
            }
            (PositionWarningType::DevSell, _) => parse(d, PositionWarningDetail::DevSell),
            _ => PositionWarningDetail::Unknown(d.clone()),
        }
    }
}

/// How many tokens a `position:warnings` connection watches, per chain.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PositionWatching {
    #[serde(default)]
    pub mints: i64,
    #[serde(default)]
    pub addresses: i64,
}

/// One warning source in a [`PositionStatusEvent`].
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PositionStatusSource {
    pub event: String,
    #[serde(rename = "type")]
    pub r#type: PositionWarningType,
    pub chain: PositionWarningChain,
    pub source_channel: String,
    /// `false` = your tier does not receive this source.
    pub delivered: bool,
    #[serde(default)]
    pub last_source_event_at: Option<String>,
    /// `"not_in_v1"` today (no warning replay).
    pub replay: String,
    #[serde(default)]
    pub durable_history: Option<String>,
}

/// `data` of the `position:status` frame sent after each subscribe on
/// `position:warnings`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PositionStatusEvent {
    pub version: i64,
    #[serde(default)]
    pub watching: PositionWatching,
    pub cap_per_connection: i64,
    #[serde(default)]
    pub sources: Vec<PositionStatusSource>,
    #[serde(default)]
    pub gap_note: Option<String>,
}

// ── Sell quote (NOT RELEASED: server flag SELL_QUOTE_API off -> HTTP 404 sell_quote_not_released) ──

/// Query for [`Token::sell_quote`](crate::api::token::Token::sell_quote).
#[derive(Debug, Clone, Default, Serialize)]
pub struct SellQuoteParams {
    /// Token amount to sell in RAW units (positive integer string, at most u64).
    /// No decimals, sign or exponent.
    pub amount: String,
}

/// One venue's exact answer or closed refusal. Every amount is `None` when
/// refused (never 0 for unknown).
#[derive(Debug, Clone, Deserialize)]
pub struct SellQuoteVenue {
    pub venue_model: String,
    pub pool: String,
    /// `"ok"` or `"refused"`.
    pub status: String,
    /// `None` when ok; one closed reason when refused (OpenAPI enum).
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub reason_detail: Option<String>,
    pub retryable: bool,
    /// Mint of the token the seller receives.
    #[serde(default)]
    pub quote_mint: Option<String>,
    #[serde(default)]
    pub quote_decimals: Option<u32>,
    /// NET amount the seller receives after every venue fee, exact integer
    /// string, raw quote units.
    #[serde(default)]
    pub amount_out_raw: Option<String>,
    #[serde(default)]
    pub gross_out_raw: Option<String>,
    /// Per-component fees in raw units of the side they are charged on.
    #[serde(default)]
    pub fees: Option<HashMap<String, String>>,
    /// ESTIMATE from a price; never feeds `amount_out_raw`.
    #[serde(default)]
    pub amount_out_sol_estimate: Option<f64>,
    /// ESTIMATE from a price; never feeds `amount_out_raw`.
    #[serde(default)]
    pub amount_out_usd_estimate: Option<f64>,
    /// `ok` | `native_price_unavailable` | `usd_price_unavailable` | `not_applicable`.
    #[serde(default)]
    pub estimate_status: Option<String>,
    /// Confirmed slot S the venue state was read at.
    #[serde(default)]
    pub as_of_slot: Option<u64>,
    #[serde(default)]
    pub head_slot: Option<u64>,
    #[serde(default)]
    pub slots_behind_head: Option<u64>,
    #[serde(default)]
    pub age_ms: Option<u64>,
    /// Always `"snapshot_not_guaranteed"`.
    pub price_semantics: String,
}

/// `GET /tokens/{mint}/sell-quote` response (contract `sell-quote.v1`).
#[derive(Debug, Clone, Deserialize)]
pub struct SellQuoteResponse {
    /// `"sell-quote.v1"`.
    pub contract: String,
    /// `"solana"`.
    pub chain: String,
    pub mint: String,
    /// `"ok"` when at least one venue returned a quote, else `"refused"`.
    pub status: String,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub reason_detail: Option<String>,
    pub retryable: bool,
    pub amount_in_raw: String,
    #[serde(default)]
    pub token_decimals: Option<u32>,
    /// Always `"snapshot_not_guaranteed"`.
    pub price_semantics: String,
    /// Quote mint -> pool with the highest `amount_out_raw` among ok venues.
    /// Different quote tokens are never ranked against each other.
    #[serde(default)]
    pub best_pool_by_quote: HashMap<String, String>,
    #[serde(default)]
    pub quotes: Vec<SellQuoteVenue>,
}
