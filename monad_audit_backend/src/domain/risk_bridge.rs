use monad_audit::{classification::risk::RiskReport, skor::RiskBreakdown};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "chain", content = "report")]
pub enum ChainReport {
    Evm(RiskReport),
}

pub type ScanPart = (ChainReport, RiskBreakdown);
