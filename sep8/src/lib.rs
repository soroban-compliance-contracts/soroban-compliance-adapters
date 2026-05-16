#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env, String, Symbol};
use soroban_compliance_primitives::{Allowlist, Attestation, AttestationStatus};

const KEY_ADMIN: Symbol = symbol_short!("ADMIN");
const KEY_KYC: Symbol = symbol_short!("KYC");

/// SEP-8 approval response variants.
#[contracttype]
pub enum ApprovalResponse {
    /// Payment may proceed as-is.
    Success,
    /// Payment is rejected; `reason` is a human-readable code.
    Rejected(String),
    /// Payment may proceed with a revised operation (not modelled here).
    Revised,
}

fn kyc_contract(env: &Env) -> Address {
    env.storage().instance().get(&KEY_KYC).unwrap()
}

fn is_approved(env: &Env, addr: &Address) -> bool {
    let kyc = kyc_contract(env);
    // Cross-contract call to whichever KYC adapter is registered.
    let att: Attestation = env.invoke_contract(
        &kyc,
        &symbol_short!("get_att"),
        soroban_sdk::vec![env, addr.to_val()],
    );
    att.status == AttestationStatus::Approved && att.expires_at > env.ledger().timestamp()
}

#[contract]
pub struct Sep8Adapter;

#[contractimpl]
impl Sep8Adapter {
    pub fn initialize(env: Env, admin: Address, kyc_contract: Address) {
        if env.storage().instance().has(&KEY_ADMIN) {
            panic!("already initialized");
        }
        env.storage().instance().set(&KEY_ADMIN, &admin);
        env.storage().instance().set(&KEY_KYC, &kyc_contract);
    }

    pub fn add_to_allowlist(env: Env, caller: Address, addr: Address) {
        caller.require_auth();
        let admin: Address = env.storage().instance().get(&KEY_ADMIN).unwrap();
        if caller != admin {
            panic!("unauthorized");
        }
        Allowlist::add(&env, &addr);
    }

    pub fn remove_from_allowlist(env: Env, caller: Address, addr: Address) {
        caller.require_auth();
        let admin: Address = env.storage().instance().get(&KEY_ADMIN).unwrap();
        if caller != admin {
            panic!("unauthorized");
        }
        Allowlist::remove(&env, &addr);
    }

    /// SEP-8 approval entry point.
    /// Returns `Success`, `Rejected(reason)`, or `Revised`.
    pub fn approve(env: Env, sender: Address, receiver: Address) -> ApprovalResponse {
        if !Allowlist::contains(&env, &sender) {
            return ApprovalResponse::Rejected(String::from_str(&env, "SENDER_NOT_ALLOWLISTED"));
        }
        if !Allowlist::contains(&env, &receiver) {
            return ApprovalResponse::Rejected(String::from_str(&env, "RECEIVER_NOT_ALLOWLISTED"));
        }
        if !is_approved(&env, &sender) {
            return ApprovalResponse::Rejected(String::from_str(&env, "SENDER_KYC_FAILED"));
        }
        if !is_approved(&env, &receiver) {
            return ApprovalResponse::Rejected(String::from_str(&env, "RECEIVER_KYC_FAILED"));
        }
        ApprovalResponse::Success
    }
}
