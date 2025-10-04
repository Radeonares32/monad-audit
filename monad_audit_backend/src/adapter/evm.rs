use std::sync::Arc;

use monad_audit::{
    classification::{classification::analyze_evm_noabi, risk::RiskReport},
    skor::RiskBreakdown,
};

pub struct EvmAdapter<'evm> {
    url: &'evm str,
    contract_address: &'evm str,
    chain_id: &'evm str,
    weth: Option<&'evm str>,
    factory_v2: Option<&'evm str>,
}

impl<'evm> EvmAdapter<'evm> {
    pub fn new(
        url: &'evm str,
        chain_id: &'evm str,
        contract_address: &'evm str,

        weth: Option<&'evm str>,
        factory_v2: Option<&'evm str>,
    ) -> Self {
        Self {
            url,
            contract_address,
            chain_id,
            weth,
            factory_v2,
        }
    }

    pub async fn evm_bytecode_analyze(
        &self,
    ) -> Result<(RiskReport, RiskBreakdown), Box<dyn std::error::Error>> {
        analyze_evm_noabi(self.url, self.contract_address).await
    }
}
