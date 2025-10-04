use serde::{Deserialize, Serialize};

use crate::classification::risk::{RiskLevel, RiskReport};

const W_ONCHAIN: f32 = 0.40;
const W_STATIC: f32  = 0.30;
const W_BEHAV: f32   = 0.20;
const W_META: f32    = 0.10;

const BASE_EMPTY_CATEGORY: u8 = 70;

trait RiskLevelScore {
    fn score(&self) -> u8;
}

impl RiskLevelScore for RiskLevel {
    fn score(&self) -> u8 {
        match self {
            RiskLevel::Info => 80,
            RiskLevel::Warn => 50,
            RiskLevel::High => 20,
        }
    }
}


trait ReportLike {
    fn items_scored(&self) -> Vec<(u8, String)>;
}

impl ReportLike for RiskReport {
    fn items_scored(&self) -> Vec<(u8, String)> {
        self.items
            .iter()
            .map(|it| (it.level.score(), it.area.to_string().to_lowercase()))
            .collect()
    }
}


#[derive(Debug, Clone,Serialize, Deserialize)]
pub struct RiskBreakdown {
    pub onchain: u8,
    pub static_analysis: u8,
    pub behavioral: u8,
    pub metadata: u8,
    pub total: u8,
}

impl RiskBreakdown {
    fn bucket(area: &str) -> &'static str {
        match area {
            // On-chain
            "lp" | "owner" | "distribution" | "lock" | "liquidity" | "renounce" => "onchain",
            // Statik
            "honeypot" | "tax" | "proxy" | "upgrade" | "blacklist" | "whitelist" => "static",
            // behavior
            "behavior" | "age" | "volume" | "activity" | "volatility" => "behavioral",
            // Metadata / Social
            "metadata" | "audit" | "verification" => "metadata",
            _ => "other",
        }
    }

    #[inline]
    fn avg(v: &Vec<u8>) -> u8 {
        if v.is_empty() {
            BASE_EMPTY_CATEGORY
        } else {
            (v.iter().map(|&x| x as u32).sum::<u32>() / v.len() as u32) as u8
        }
    }

    pub fn from_report<R: ReportLike>(rep: &R) -> Self {
        let mut onchain_scores = Vec::<u8>::new();
        let mut static_scores  = Vec::<u8>::new();
        let mut behav_scores   = Vec::<u8>::new();
        let mut meta_scores    = Vec::<u8>::new();

        for (score, area) in rep.items_scored() {
            match Self::bucket(area.as_str()) {
                "onchain"    => onchain_scores.push(score),
                "static"     => static_scores.push(score),
                "behavioral" => behav_scores.push(score),
                "metadata"    => meta_scores.push(score),
                _ => {}
            }
        }

        let onchain         = Self::avg(&onchain_scores);
        let static_analysis = Self::avg(&static_scores);
        let behavioral      = Self::avg(&behav_scores);
        let metadata        = Self::avg(&meta_scores);

        let total = ((onchain as f32 * W_ONCHAIN)
            + (static_analysis as f32 * W_STATIC)
            + (behavioral as f32 * W_BEHAV)
            + (metadata as f32 * W_META))
            .round() as u8;

        Self { onchain, static_analysis, behavioral, metadata, total }
    }
}
