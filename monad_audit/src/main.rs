use alloy::primitives::Address;
use url::Url;

use crate::classification::classification::analyze_evm_noabi;

mod classification;
mod skor;

#[tokio::main]
async fn main() {

    let rpc_url_monad = "https://rpc.ankr.com/monad_testnet";

     let monad_address: Address = "0xFe140E1dCE99be9F4f15D657cD9B7bF622270C50"
        .parse()
        .unwrap();

    let analyze =  analyze_evm_noabi(rpc_url_monad,monad_address).await;
    
    println!("analyze {:#?}",analyze);
}
