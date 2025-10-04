use std::collections::HashMap;

use alloy::hex as alloy_hex;
use alloy::primitives::{Address, B256, Bytes, U256};
use alloy::providers::{Provider, ProviderBuilder};
use alloy::rpc::types::eth::TransactionRequest;
use hex_literal::hex;

use crate::classification::constants::constants::{EIP1967_ADMIN_SLOT_BYTES, EIP1967_BEACON_SLOT_BYTES, EIP1967_IMPLEMENTATION_SLOT_BYTES};
use crate::classification::constants::sel::*;
use crate::classification::risk::{RiskLevel, RiskReport};
use crate::skor::RiskBreakdown;



#[derive(Clone, Copy)]
enum ScanSource {
    Primary,
    Implementation,
    BeaconImpl,
    Eip1167Impl,
}

#[derive(Default)]
struct Flags {
    has_owner: bool,
    has_mint: bool,
    has_pause: bool,
    has_transfer: bool,
    taxish: bool,
    limits: bool,
    lists: bool,
}

#[inline]
fn b256_from(bytes: [u8; 32]) -> B256 {
    B256::from(bytes)
}

#[inline]
fn has_delegatecall_opcode(code: &[u8]) -> bool {
    const OP_DELEGATECALL: u8 = 0xf4;
    count_opcode(code, OP_DELEGATECALL) > 0 // PUSH-skip'li sayacı zaten yazdın
}

#[inline]
fn count_opcode(code: &[u8], opcode: u8) -> usize {
    let mut i = 0usize;
    let mut cnt = 0usize;
    while i < code.len() {
        let op = code[i];
        if op >= 0x60 && op <= 0x7f {
            let n = (op - 0x60 + 1) as usize;
            i += 1 + n;
            continue;
        }
        if op == opcode {
            cnt += 1;
        }
        i += 1;
    }
    cnt
}

#[inline]
fn monad_deferred_sensitive(code: &[u8]) -> (bool, usize, usize) {
    const OP_TIMESTAMP: u8 = 0x42;
    const OP_NUMBER: u8 = 0x43;

    let ts = count_opcode(code, OP_TIMESTAMP);
    let bn = count_opcode(code, OP_NUMBER);

    let sensitive = (ts + bn) >= 2;
    (sensitive, ts, bn)
}

#[inline]
fn pad32_be(immediate: &[u8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    let n = immediate.len().min(32);
    out[32 - n..].copy_from_slice(&immediate[..n]);
    out
}

fn human_supply(ts: U256, decimals: u8) -> String {
    if decimals == 0 {
        return ts.to_string();
    }
    let ten = U256::from(10);
    let base = ten.pow(U256::from(decimals));
    let int = ts / base;
    let frac = (ts % base).to_string();
    format!("{}.{:0>decimals$}", int, frac, decimals = decimals as usize)
}

fn monad_hot_write_slots(code: &[u8]) -> Vec<(B256, usize)> {
    const OP_SSTORE: u8 = 0x55;
    const OP_SHA3: u8 = 0x20; // KECCAK256
    let mut i = 0usize;

    let mut last_push_imm: Option<Vec<u8>> = None;
    let mut since_push = 0usize;
    let mut seen_sha3_after_push = false;

    let mut freq: HashMap<B256, usize> = HashMap::new();

    while i < code.len() {
        let op = code[i];

        if (0x60..=0x7f).contains(&op) {
            // PUSH1..PUSH32
            let n = (op - 0x60 + 1) as usize;
            let start = i + 1;
            let end = (i + 1 + n).min(code.len());
            let imm = &code[start..end];
            last_push_imm = Some(imm.to_vec());
            since_push = 0;
            seen_sha3_after_push = false;
            i = end;
            continue;
        }

        if op == OP_SHA3 {
            if last_push_imm.is_some() {
                seen_sha3_after_push = true; // mapping/key hash
            }
        }

        if op == OP_SSTORE {
            if let Some(imm) = &last_push_imm {
                if since_push <= 8 && !seen_sha3_after_push {
                    let key32 = pad32_be(imm);
                    if !is_noisy_immediate32(&key32) {
                        let key = B256::from(key32);
                        *freq.entry(key).or_insert(0) += 1;
                    }
                }
            }
            // SSTORE
            last_push_imm = None;
            since_push = 0;
            seen_sha3_after_push = false;
            i += 1;
            continue;
        }

        since_push = since_push.saturating_add(1);
        i += 1;
    }

    let mut v: Vec<(B256, usize)> = freq.into_iter().filter(|(_, c)| *c >= 2).collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    v
}

fn monad_state_heavy_heuristic(code: &[u8]) -> (bool, usize, usize) {
    const OP_SLOAD: u8 = 0x54;
    const OP_SSTORE: u8 = 0x55;

    let sload = count_opcode(code, OP_SLOAD);
    let sstore = count_opcode(code, OP_SSTORE);

    let state_heavy = sstore >= 16 || (sload + sstore) >= 64;
    (state_heavy, sload, sstore)
}

fn monad_parallel_conflict_candidates(code: &[u8]) -> Vec<&'static str> {
    use crate::classification::constants::sel::*;

    let mut present: Vec<&'static str> = Vec::new();

    let check = |bytes: &[u8], s: [u8; 4]| -> bool { bytes.windows(4).any(|w| w == s) };

    // AMM/DEX
    if check(code, ADD_LIQUIDITY) {
        present.push("addLiquidity");
    }
    if check(code, REMOVE_LIQUIDITY) {
        present.push("removeLiquidity");
    }
    if check(code, SYNC) {
        present.push("sync");
    }
    if check(code, SKIM) {
        present.push("skim");
    }
    if check(code, SWAP_EXACT_TOKENS) {
        present.push("swapExactTokens");
    }
    if check(code, SWAP_TOKENS_EXACT) {
        present.push("swapTokensForExact");
    }

    // ERC20 mutation
    if check(code, TRANSFER) {
        present.push("transfer");
    }
    if check(code, TRANSFER_FROM) {
        present.push("transferFrom");
    }
    if check(code, APPROVE) {
        present.push("approve");
    }
    if check(code, MINT) {
        present.push("mint");
    }
    if check(code, BURN) {
        present.push("burn");
    }

    if check(code, SET_TRADING) {
        present.push("setTradingEnabled");
    }
    if check(code, SET_MAX_TX) {
        present.push("setMaxTxAmount");
    }
    if check(code, SET_MAX_WAL) {
        present.push("setMaxWallet");
    }

    present
}

async fn emit_monad_signals(
    rpc_url: &str,
    token: Address,
    analysis_code: &[u8],
    chosen_source: ScanSource,
    report: &mut RiskReport,
) -> anyhow::Result<()> {
    // --- 1) STATE-HEAVY
    let (state_heavy, sload, sstore) = monad_state_heavy_heuristic(analysis_code);
    let src = match chosen_source {
        ScanSource::Implementation => "implementation",
        ScanSource::BeaconImpl => "beacon_impl",
        ScanSource::Eip1167Impl => "eip1167_impl",
        ScanSource::Primary => "primary",
    };

    if state_heavy {
        report.push(
            RiskLevel::Warn,
            "Monad".to_string(),
            "State-heavy code heuristic triggered",
            format!("SLOAD={sload}, SSTORE={sstore}, source={src}"),
        );
    } else {
        report.push(
            RiskLevel::Info,
            "Monad".to_string(),
            "State access seems moderate",
            format!("SLOAD={sload}, SSTORE={sstore}"),
        );
    }

    // PARALLEL-CONFLICT
    let candidates = monad_parallel_conflict_candidates(analysis_code);
    if !candidates.is_empty() {
        let level = match candidates.len() {
            0..=2 => RiskLevel::Info,
            3..=5 => RiskLevel::Warn,
            _ => RiskLevel::High,
        };
        report.push(
            level,
            "Monad".to_string(),
            "Potential parallel-execution conflict set detected",
            format!("functions={:?}", candidates),
        );
    }

    //DEFERRED-SENSITIVE
    let (deferred, ts, bn) = monad_deferred_sensitive(analysis_code);
    report.push(
        if deferred {
            RiskLevel::Warn
        } else {
            RiskLevel::Info
        },
        "Monad".to_string(),
        if deferred {
            "Deferred-execution sensitive patterns"
        } else {
            "No strong deferred sensitivity"
        }
        .to_string(),
        format!("ops: TIMESTAMP={ts}, NUMBER={bn}, source={src}"),
    );

    // --- 4) HOT WRITE SLOTS
    let hot = monad_hot_write_slots(analysis_code);
    if !hot.is_empty() {
        let uniq = hot.len();
        let total: usize = hot.iter().map(|(_, c)| *c).sum();
        let level = if total >= 8 && uniq <= 3 {
            RiskLevel::Warn
        } else {
            RiskLevel::Info
        };

        let preview: Vec<String> = hot
            .iter()
            .take(3)
            .map(|(k, c)| format!("{}x @0x{}", c, alloy_hex::encode(k)))
            .collect();

        report.push(
            level,
            "Monad".to_string(),
            "Hot write slots (constant-slot concentration)",
            format!("uniq={}, total={}, top={}", uniq, total, preview.join(", ")),
        );
    }

    Ok(())
}

pub async fn get_storage_32<P: Provider>(
    provider: &P,
    addr: Address,
    slot: B256,
) -> anyhow::Result<[u8; 32]> {
    let raw_b256: B256 = provider.get_storage_at(addr, slot.into()).await?.into();

    let bytes: [u8; 32] = raw_b256.into(); // <— B256 implements Into<[u8;32]>
    Ok(bytes)
}
fn has_selector(code: &[u8], sel: [u8; 4]) -> bool {
    code.windows(4).any(|w| w == sel)
}

fn try_eip1167_impl(code: &[u8]) -> Option<Address> {
    const PREFIX: &[u8] = &[0x36, 0x3d, 0x3d, 0x37, 0x3d, 0x3d, 0x3d, 0x36, 0x3d, 0x73];
    const SUFFIX: &[u8] = &[
        0x5a, 0xf4, 0x3d, 0x82, 0x80, 0x3e, 0x90, 0x3d, 0x91, 0x60, 0x2b, 0x57, 0xfd, 0x5b, 0xf3,
    ];
    if code.len() != PREFIX.len() + 20 + SUFFIX.len() {
        return None;
    }
    if &code[..PREFIX.len()] != PREFIX {
        return None;
    }
    if &code[code.len() - SUFFIX.len()..] != SUFFIX {
        return None;
    }
    Some(Address::from_slice(&code[PREFIX.len()..PREFIX.len() + 20]))
}

fn scan_code_flags(code_bytes: &[u8]) -> Flags {
    use crate::classification::constants::sel::*;
    let has_owner = has_selector(code_bytes, OWNER);
    let has_mint = has_selector(code_bytes, MINT) || has_selector(code_bytes, SET_MINTER);
    let has_pause = has_selector(code_bytes, PAUSE)
        || has_selector(code_bytes, UNPAUSE)
        || has_selector(code_bytes, PAUSED);
    let has_transfer =
        has_selector(code_bytes, TRANSFER_OWN) || has_selector(code_bytes, RENOUNCE_OWN);

    let taxish = has_selector(code_bytes, SET_TAX)
        || has_selector(code_bytes, SET_FEES)
        || has_selector(code_bytes, SET_PARAMS);
    let limits = has_selector(code_bytes, SET_MAX_TX)
        || has_selector(code_bytes, SET_MAX_WAL)
        || has_selector(code_bytes, COOLDOWN)
        || has_selector(code_bytes, SET_TRADING);
    let lists = has_selector(code_bytes, BLACKLIST) || has_selector(code_bytes, WHITELIST);

    Flags {
        has_owner,
        has_mint,
        has_pause,
        has_transfer,
        taxish,
        limits,
        lists,
    }
}

async fn call_no_abi<P: Provider>(provider: &P, to: Address, data: &[u8]) -> anyhow::Result<Bytes> {
    let tx = TransactionRequest::default()
        .to(to)
        .input(Bytes::copy_from_slice(data).into());

    let out = provider.call(tx).await?;

    Ok(out)
}

fn decode_address_32(ret: &[u8]) -> Option<Address> {
    if ret.len() < 32 {
        return None;
    }
    Some(Address::from_slice(&ret[12..32]))
}
fn decode_u256_32(ret: &[u8]) -> Option<U256> {
    if ret.len() < 32 {
        return None;
    }
    Some(U256::from_be_slice(&ret[0..32]))
}
fn decode_bool_32(ret: &[u8]) -> Option<bool> {
    if ret.len() < 32 {
        return None;
    }
    Some(ret[31] == 1u8)
}

fn looks_like_delegate_proxy(code: &[u8]) -> bool {
    //delegatecall
    has_delegatecall_opcode(code)
}

fn is_noisy_immediate32(x: &[u8]) -> bool {
    let all_zeros = x.iter().all(|&b| b == 0);
    let all_ffs = x.iter().all(|&b| b == 0xff);
    if all_zeros || all_ffs {
        return true;
    }

    let tail = &x[16..];
    let tail_zeros = tail.iter().all(|&b| b == 0);
    let tail_ffs = tail.iter().all(|&b| b == 0xff);
    tail_zeros || tail_ffs
}

pub async fn analyze_evm_noabi(
    rpc_url: &str,
    token: &str,
) -> Result<(RiskReport, RiskBreakdown), Box<dyn std::error::Error>> {
    use crate::classification::constants::sel::*;
    use crate::classification::risk::{RiskLevel, RiskReport};

    let contract_address:Address =token.parse().unwrap(); 

    let provider = alloy::providers::ProviderBuilder::new().connect_http(rpc_url.parse()?);

    let code = provider.get_code_at(contract_address).await?;

    let code_bytes: &[u8] = code.as_ref();

    let mut report = RiskReport {
        address: Some(contract_address),
        items: vec![],
        owner: None,
        renounced: None,
        lp_pair: None,
        lp_owner_balance: None,
        honeypot_hint: None,
    };

    if code_bytes.is_empty() {
        report.push(
            RiskLevel::Warn,
            "Bytecode".to_string(),
            "Address has empty code (EOA or selfdestructed?)",
            "eth_getCode == 0x",
        );
        let breakdown = RiskBreakdown::from_report(&report);
        return Ok((report, breakdown));
    }

    // --- PROXY: EIP-1967
    let impl_slot = b256_from(EIP1967_IMPLEMENTATION_SLOT_BYTES);
    let admin_slot = b256_from(EIP1967_ADMIN_SLOT_BYTES);

    let impl_raw = get_storage_32(&provider, contract_address, impl_slot)
        .await
        .unwrap_or([0u8; 32]);
    let admin_raw = get_storage_32(&provider, contract_address, admin_slot)
        .await
        .unwrap_or([0u8; 32]);

    let impl_addr = if impl_raw != [0u8; 32] {
        Some(Address::from_slice(&impl_raw[12..32]))
    } else {
        None
    };

    let admin_addr = if admin_raw != [0u8; 32] {
        Some(Address::from_slice(&admin_raw[12..32]))
    } else {
        None
    };

    let beacon_slot = b256_from(EIP1967_BEACON_SLOT_BYTES);
    let beacon_raw = get_storage_32(&provider, contract_address, beacon_slot)
        .await
        .unwrap_or([0u8; 32]);
    let beacon_addr = if beacon_raw != [0u8; 32] {
        Some(Address::from_slice(&beacon_raw[12..32]))
    } else {
        None
    };

    if let Some(ia) = impl_addr {
        report.push(
            RiskLevel::Info,
            "Proxy".to_string(),
            "EIP-1967 proxy detected (implementation slot non-zero)",
            format!("implementation={ia:#x}"),
        );
    }
    if let Some(adm) = admin_addr {
        report.push(
            RiskLevel::Info,
            "Proxy".to_string(),
            "EIP-1967 admin slot set",
            format!("admin={adm:#x}"),
        );
    }

    let mut flags = scan_code_flags(code_bytes);
    let mut analysis_code: Vec<u8> = code_bytes.to_vec();

    let mut impl_flags: Option<Flags> = None;
    let mut chosen_source = ScanSource::Primary;

    if let Some(ia) = impl_addr {
        let impl_code = provider.get_code_at(ia).await?;
        let impl_bytes: &[u8] = impl_code.as_ref();
        if !impl_bytes.is_empty() {
            impl_flags = Some(scan_code_flags(impl_bytes));
            chosen_source = ScanSource::Implementation;
            analysis_code = impl_bytes.to_vec();
            report.push(
                RiskLevel::Info,
                "Proxy".to_string(),
                "Implementation bytecode scanned",
                format!("impl_code_len={}, source=implementation", impl_bytes.len()),
            );
        }
    }

    // --- EIP-1167 minimal proxy
    let mut eip1167_impl: Option<Address> = None;
    if impl_addr.is_none() {
        if let Some(ia) = try_eip1167_impl(code_bytes) {
            eip1167_impl = Some(ia);
            report.push(
                RiskLevel::Info,
                "Proxy".to_string(),
                "EIP-1167 minimal proxy detected",
                format!("impl={ia:#x}"),
            );
            let impl_code = provider.get_code_at(ia).await?;
            let impl_bytes = impl_code.as_ref();
            if !impl_bytes.is_empty() {
                impl_flags = Some(scan_code_flags(impl_bytes));
                chosen_source = ScanSource::Eip1167Impl;
                analysis_code = impl_bytes.to_vec();
                report.push(
                    RiskLevel::Info,
                    "Proxy".to_string(),
                    "Implementation bytecode scanned via EIP-1167",
                    format!("impl_code_len={}, source=eip1167", impl_bytes.len()),
                );
            }
        }
    }

    // --- Beacon proxy
    if impl_addr.is_none() && eip1167_impl.is_none() {
        if let Some(baddr) = beacon_addr {
            let sel_impl: [u8; 4] = [0x5c, 0x60, 0xda, 0x1b];
            if let Ok(out) = call_no_abi(&provider, baddr, &sel_impl).await {
                if let Some(ia) = decode_address_32(out.as_ref()) {
                    report.push(
                        RiskLevel::Info,
                        "Proxy".to_string(),
                        "Beacon proxy detected (beacon slot non-zero)",
                        format!("beacon={baddr:#x}, impl={ia:#x}"),
                    );
                    let impl_code = provider.get_code_at(ia).await?;
                    let impl_bytes = impl_code.as_ref();
                    if !impl_bytes.is_empty() {
                        impl_flags = Some(scan_code_flags(impl_bytes));
                        chosen_source = ScanSource::BeaconImpl;
                        analysis_code = impl_bytes.to_vec();
                        report.push(
                            RiskLevel::Info,
                            "Proxy".to_string(),
                            "Implementation bytecode scanned via Beacon",
                            format!("impl_code_len={}, source=beacon", impl_bytes.len()),
                        );
                    }
                }
            }
        }
    }

    if matches!(chosen_source, ScanSource::Primary)
        && impl_addr.is_none()
        && beacon_addr.is_none()
        && eip1167_impl.is_none()
    {
        if looks_like_delegate_proxy(code_bytes) {
            report.push(
                RiskLevel::Info,
                "Proxy".to_string(),
                "Delegatecall-based proxy pattern suspected",
                "heuristic: DELEGATECALL opcode observed without EIP-1967 slots",
            );
        }
    }

    let (flags, source_label) = match impl_flags {
        Some(f) => (
            f,
            match chosen_source {
                ScanSource::Implementation => "implementation",
                ScanSource::BeaconImpl => "beacon_impl",
                ScanSource::Eip1167Impl => "eip1167_impl",
                ScanSource::Primary => "primary",
            },
        ),
        None => (flags, "primary"),
    };

    if flags.has_mint {
        report.push(
            RiskLevel::High,
            "Owner".to_string(),
            "Mint function(s) detected → total supply can be increased",
            format!("selector(s): mint/setMinter | source={source_label}"),
        );
    }
    if flags.lists {
        report.push(
            RiskLevel::High,
            "Owner".to_string(),
            "Blacklist/Whitelist controls detected → user transfers can be restricted",
            format!("selector(s): blacklist/whitelist | source={source_label}"),
        );
    }
    if flags.has_pause {
        report.push(
            RiskLevel::Warn,
            "Owner".to_string(),
            "Pause/Unpause detected → contract operations can be frozen",
            format!("selector(s): pause/unpause/paused | source={source_label}"),
        );
    }
    if flags.has_transfer {
        report.push(
            RiskLevel::Info,
            "Owner".to_string(),
            "transferOwnership/renounceOwnership present",
            format!("selector(s): transferOwnership/renounceOwnership | source={source_label}"),
        );
    }
    if flags.taxish {
        report.push(
            RiskLevel::Warn,
            "Tax".to_string(),
            "Tax/fee management functions detected (buy/sell fees may be adjustable)",
            format!("selector(s): setTax/setFees/setParams | source={source_label}"),
        );
    }
    if flags.limits {
        report.push(
        RiskLevel::Warn,
        "Honeypot".to_string(),
        "Trading/limits toggles detected (maxTx, maxWallet, cooldown, tradingEnabled)",
        format!("selector(s): setTradingEnabled/setMaxTxAmount/setMaxWallet/setCooldown | source={source_label}"),
    );
    }

    // (owner/paused/totalSupply/decimals)

    if flags.has_owner {
        if let Ok(out) = call_no_abi(&provider, contract_address, &OWNER).await {
            if let Some(o) = decode_address_32(out.as_ref()) {
                report.owner = Some(o);
                let renounced = o == Address::ZERO;
                report.renounced = Some(renounced);
                if renounced {
                    report.push(
                        RiskLevel::Info,
                        "Owner".to_string(),
                        "Ownership appears renounced",
                        "owner()==0x0000000000000000000000000000000000000000",
                    );
                } else {
                    report.push(
                        RiskLevel::Warn,
                        "Owner".to_string(),
                        "Ownership not renounced",
                        format!("owner={o:#x}"),
                    );
                }
            }
        }
    }

    if flags.has_pause && has_selector(code_bytes, PAUSED) {
        if let Ok(out) = call_no_abi(&provider, contract_address, &PAUSED).await {
            if let Some(p) = decode_bool_32(out.as_ref()) {
                if p {
                    report.push(
                        RiskLevel::Warn,
                        "Owner".to_string(),
                        "Contract is currently paused",
                        "paused()==true",
                    );
                } else {
                    report.push(
                        RiskLevel::Info,
                        "Owner".to_string(),
                        "Contract pause status false",
                        "paused()==false",
                    );
                }
            }
        }
    }

    if flags.has_owner || has_selector(code_bytes, TOTAL_SUPPLY) {
        if let Ok(out) = call_no_abi(&provider, contract_address, &TOTAL_SUPPLY).await {
            if let Some(ts) = decode_u256_32(out.as_ref()) {
                report.push(
                    RiskLevel::Info,
                    "Metadata".to_string(),
                    "totalSupply read",
                    format!("totalSupply={ts}"),
                );
            }
        }
    }

    if has_selector(code_bytes, DECIMALS) {
        if let Ok(out) = call_no_abi(&provider, contract_address, &DECIMALS).await {
            if let Some(d) = decode_u256_32(out.as_ref()) {
                let dec = u8::try_from(d).unwrap_or(18);
                report.push(
                    RiskLevel::Info,
                    "Metadata".to_string(),
                    "decimals read",
                    format!("decimals={dec}"),
                );
            }
        }
    }

    emit_monad_signals(rpc_url, contract_address, &analysis_code, chosen_source, &mut report).await?;

    // --- 5) Honeypot hint
    report.honeypot_hint = Some(flags.limits || flags.taxish);

    let breakdown = RiskBreakdown::from_report(&report);

    Ok((report, breakdown))
}
