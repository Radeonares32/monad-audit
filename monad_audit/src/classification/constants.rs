pub(crate) mod constants {
    use alloy::{
        hex::FromHex,
        primitives::{Address, B256},
    };
    use hex_literal::hex;

    pub(crate) const ERC20_FUNCS: [&str; 6] = [
        "totalsupply",
        "balanceof",
        "transfer",
        "approve",
        "allowance",
        "transferfrom",
    ];

    pub(crate) const ERC20_EVENTS: [&str; 2] = ["transfer", "approval"];

    pub(crate) const ERC721_FUNCS: [&str; 7] = [
        "balanceof",
        "ownerof",
        "approve",
        "getapproved",
        "setapprovalforall",
        "isapprovedforall",
        "transferfrom",
    ];

    pub(crate) const ERC721_EVENTS: [&str; 3] = ["transfer", "approval", "approvalforall"];

    pub const DEAD_1: Address = Address::ZERO;
    const DEAD_2: Address = alloy::primitives::address!("000000000000000000000000000000000000dEaD");

    // KECCAK("eip1967.proxy.implementation") - 1
    pub const EIP1967_IMPLEMENTATION_SLOT_BYTES: [u8; 32] =
        hex!("360894a13ba1a3210667c828492db98dca3e2076cc3735a920a3ca505d382bbc");

    // KECCAK("eip1967.proxy.admin") - 1
    pub const EIP1967_ADMIN_SLOT_BYTES: [u8; 32] =
        hex!("b53127684a568b3173ae13b9f8a6016e243e63b6e8ee1178d6a717850b5d6103");

    pub const EIP1967_BEACON_SLOT_BYTES: [u8; 32] =
        hex!("a3f0ad74e5423aebfd80d3ef4346578335a9a72aeaee59ff6cb3582b35133d50");
}

#[rustfmt::skip]
pub(crate) mod sel {
    pub const OWNER:        [u8;4] = [0x8d,0xa5,0xcb,0x5b]; // owner()
    pub const TRANSFER_OWN: [u8;4] = [0xf2,0xfd,0xe3,0x8b]; // transferOwnership(address)
    pub const RENOUNCE_OWN: [u8;4] = [0x71,0x50,0x18,0xa6]; // renounceOwnership()

    pub const PAUSE:        [u8;4] = [0x84,0x56,0xcb,0x59]; // pause()
    pub const UNPAUSE:      [u8;4] = [0x3f,0x4b,0xa8,0x3a]; // unpause()
    pub const PAUSED:       [u8;4] = [0x5c,0x97,0x5a,0xbb]; // paused()

    pub const MINT:         [u8;4] = [0x40,0xc1,0x0f,0x19]; // mint(address,uint256)
    pub const SET_MINTER:   [u8;4] = [0xa9,0x07,0x0a,0x1c]; // setMinter(address,bool)
    pub const BURN:         [u8;4] = [0x42,0x96,0x66,0x5e]; // burn(uint256)

    pub const TOTAL_SUPPLY: [u8;4] = [0x18,0x16,0x0d,0xdd]; // totalSupply()
    pub const DECIMALS:     [u8;4] = [0x31,0x3c,0xe5,0x67]; // decimals()
    pub const NAME:         [u8;4] = [0x06,0xfd,0xde,0x03]; // name() (string)
    pub const SYMBOL:       [u8;4] = [0x95,0xd8,0x9b,0x41]; // symbol()

    // “honeypot/tax/limits”
    pub const SET_TAX:      [u8;4] = [0x87,0x64,0xf8,0x80]; // setTax(uint256)
    pub const SET_FEES:     [u8;4] = [0xf2,0x0d,0x3f,0xe0]; // setFees(...) (çok değişken)
    pub const SET_PARAMS:   [u8;4] = [0x52,0x3f,0x25,0x5f]; // setParams(...) (çok değişken)
    pub const SET_MAX_TX:   [u8;4] = [0xe0,0x8a,0x39,0xa1]; // setMaxTxAmount(uint256)
    pub const SET_MAX_WAL:  [u8;4] = [0x30,0x40,0x02,0x1a]; // setMaxWallet(uint256)
    pub const SET_TRADING:  [u8;4] = [0xa2,0x2a,0x0f,0xf2]; // setTradingEnabled(bool)
    pub const EXCL_FEE:     [u8;4] = [0x70,0xa0,0x82,0x31]; // setIsExcludedFromFee(address,bool)
    pub const COOLDOWN:     [u8;4] = [0xa1,0x5d,0x7d,0xbb]; // setCooldownEnabled(bool)
    pub const BLACKLIST:    [u8;4] = [0x8f,0x4f,0x8e,0x73]; // setBlacklist(address,bool) 
    pub const WHITELIST:    [u8;4] = [0x62,0x44,0x88,0x9f]; // setWhitelist(address,bool)

    // AMM / DEX
pub const ADD_LIQUIDITY: [u8;4]       = [0xf3, 0x05, 0xd7, 0x19]; // addLiquidity(...) örnek
pub const REMOVE_LIQUIDITY: [u8;4]    = [0x02, 0xe9, 0x0d, 0x65]; // removeLiquidity(...)
pub const SYNC: [u8;4]                = [0xff, 0xf0, 0x84, 0x6e]; // sync()
pub const SKIM: [u8;4]                = [0xbc, 0x25, 0x0a, 0xb6]; // skim(address)
pub const SWAP_EXACT_TOKENS: [u8;4]   = [0x38, 0xed, 0x17, 0x39]; // swapExactTokensForTokens(uint,uint,...)
pub const SWAP_TOKENS_EXACT: [u8;4]   = [0x4a, 0x25, 0xd9, 0x11]; // swapTokensForExactTokens(...)

// ERC20 
pub const TRANSFER: [u8;4]            = [0xa9, 0x05, 0x9c, 0xbb]; // transfer(address,uint256)
pub const TRANSFER_FROM: [u8;4]       = [0x23, 0xb8, 0x72, 0xdd]; // transferFrom(address,address,uint256)
pub const APPROVE: [u8;4]             = [0x09, 0x5e, 0xa7, 0xb3]; // approve(address,uint256)

}
