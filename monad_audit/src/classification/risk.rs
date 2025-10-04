use alloy::primitives::{Address, U256};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy,Serialize, Deserialize)]
pub enum RiskLevel {
    Info,
    Warn,
    High,
}

#[derive(Debug, Clone,Serialize, Deserialize)]
pub struct RiskItem {
    pub level: RiskLevel,
    pub area: String,
    pub message: String,
    pub evidence: String,
}

#[derive(Debug, Clone,Serialize, Deserialize)]
pub struct RiskReport {
    pub address: Option<Address>,

    // Statik (ABI)
    pub items: Vec<RiskItem>,

    // On-chain
    pub owner: Option<Address>,
    pub renounced: Option<bool>,

    pub lp_pair: Option<Address>,
    pub lp_owner_balance: Option<U256>,
    pub honeypot_hint: Option<bool>,
}

impl RiskReport {
    pub fn push(
        &mut self,
        level: RiskLevel,
        area: String,
        msg: impl Into<String>,
        ev: impl Into<String>,
    ) {
        self.items.push(RiskItem {
            level,
            area,
            message: msg.into(),
            evidence: ev.into(),
        });
    }
}
