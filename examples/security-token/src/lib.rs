#![no_std]

//! Security token: allowlist + valid KYC attestation required on both sides.

use soroban_sdk::{contract, contractimpl, symbol_short, token, Address, Env, Symbol};
use soroban_compliance_primitives::{Allowlist, Attestation, AttestationStatus};

const KEY_ADMIN: Symbol = symbol_short!("ADMIN");
const KEY_TOKEN: Symbol = symbol_short!("TOKEN");
const KEY_KYC: Symbol = symbol_short!("KYC");

fn require_kyc(env: &Env, addr: &Address) {
    let kyc: Address = env.storage().instance().get(&KEY_KYC).unwrap();
    let att: Attestation = env.invoke_contract(
        &kyc,
        &symbol_short!("get_att"),
        soroban_sdk::vec![env, addr.to_val()],
    );
    assert!(
        att.status == AttestationStatus::Approved && att.expires_at > env.ledger().timestamp(),
        "kyc required"
    );
}

#[contract]
pub struct SecurityToken;

#[contractimpl]
impl SecurityToken {
    pub fn initialize(env: Env, admin: Address, underlying_token: Address, kyc_contract: Address) {
        if env.storage().instance().has(&KEY_ADMIN) {
            panic!("already initialized");
        }
        env.storage().instance().set(&KEY_ADMIN, &admin);
        env.storage().instance().set(&KEY_TOKEN, &underlying_token);
        env.storage().instance().set(&KEY_KYC, &kyc_contract);
    }

    pub fn add_to_allowlist(env: Env, caller: Address, addr: Address) {
        caller.require_auth();
        Self::require_admin(&env, &caller);
        Allowlist::add(&env, &addr);
    }

    pub fn remove_from_allowlist(env: Env, caller: Address, addr: Address) {
        caller.require_auth();
        Self::require_admin(&env, &caller);
        Allowlist::remove(&env, &addr);
    }

    /// Transfer enforces allowlist AND valid KYC on sender and receiver.
    pub fn transfer(env: Env, from: Address, to: Address, amount: i128) {
        from.require_auth();
        assert!(Allowlist::contains(&env, &from), "sender not allowlisted");
        assert!(Allowlist::contains(&env, &to), "receiver not allowlisted");
        require_kyc(&env, &from);
        require_kyc(&env, &to);

        let token_addr: Address = env.storage().instance().get(&KEY_TOKEN).unwrap();
        token::Client::new(&env, &token_addr).transfer(&from, &to, &amount);
    }

    fn require_admin(env: &Env, caller: &Address) {
        let admin: Address = env.storage().instance().get(&KEY_ADMIN).unwrap();
        assert_eq!(caller, &admin, "unauthorized");
    }
}
