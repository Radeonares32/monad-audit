use monad_audit::{classification::risk::RiskReport, skor::RiskBreakdown};
use serde::{Deserialize, Serialize};

use crate::domain::risk_bridge::ScanPart;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanRequest {
    pub network: String,
    pub contract: String,
    pub weth: Option<String>,
    pub factory_v2: Option<String>,
}

#[derive(Serialize)]
pub struct ScanResponse {
    pub data: Result<(RiskReport, RiskBreakdown), String>,
}
