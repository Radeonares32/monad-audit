use actix_web::{HttpResponse, post, web};
use monad_audit::{classification::risk::RiskReport, skor::RiskBreakdown};

use crate::{
    adapter::evm::EvmAdapter,
    api::dtos::{ScanRequest, ScanResponse},
};

#[post("/scan")]
pub async fn scan(req: web::Json<ScanRequest>) -> actix_web::Result<HttpResponse> {
    let chain = req.network.to_ascii_lowercase();
    let address = req.contract.clone();

    let res: Result<(RiskReport, RiskBreakdown), Box<dyn std::error::Error>> = match chain.as_str()
    {
        "monad_testnet" => {
            let adapter = EvmAdapter::new(
                "https://rpc.ankr.com/monad_testnet",
                "2810",
                &address,
                req.weth.as_deref(),
                req.factory_v2.as_deref(),
            );
            adapter.evm_bytecode_analyze().await
        }

        _ => {
            return Ok(HttpResponse::BadRequest().body("unsupported chain"));
        }
    };

    match res {
        Ok(parts) => Ok(HttpResponse::Ok().json(ScanResponse { data: Ok(parts) })),
        Err(e) => Ok(HttpResponse::BadRequest().body(e.to_string())),
    }
}
