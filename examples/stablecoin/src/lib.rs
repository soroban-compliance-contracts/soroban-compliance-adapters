#![no_std]

//! Minimal stablecoin that gates transfers behind an allowlist.

use soroban_sdk::{contract, contractimpl, symbol_short, token, Address, Env, Symbol};
use soroban_compliance_primitives::Allowlist;

const KEY_ADMIN: Symbol = symbol_short!("ADMIN");
const KEY_TOKEN: Symbol = symbol_short!("TOKEN");

#[contract]
pub struct Stablecoin;

#[contractimpl]
impl Stablecoin {
    pub fn initialize(env: Env, admin: Address, underlying_token: Address) {
        if env.storage().instance().has(&KEY_ADMIN) {
            panic!("already initialized");
        }
        env.storage().instance().set(&KEY_ADMIN, &admin);
        env.storage().instance().set(&KEY_TOKEN, &underlying_token);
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

    /// Transfer `amount` from `from` to `to`, enforcing allowlist on both sides.
    pub fn transfer(env: Env, from: Address, to: Address, amount: i128) {
        from.require_auth();
        assert!(Allowlist::contains(&env, &from), "sender not allowlisted");
        assert!(Allowlist::contains(&env, &to), "receiver not allowlisted");

        let token_addr: Address = env.storage().instance().get(&KEY_TOKEN).unwrap();
        let token = token::Client::new(&env, &token_addr);
        token.transfer(&from, &to, &amount);
    }

    fn require_admin(env: &Env, caller: &Address) {
        let admin: Address = env.storage().instance().get(&KEY_ADMIN).unwrap();
        assert_eq!(caller, &admin, "unauthorized");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::testutils::Address as _;
    use soroban_sdk::Env;

    #[test]
    fn transfer_blocked_when_not_allowlisted() {
        let env = Env::default();
        env.mock_all_auths();

        let token_admin = Address::generate(&env);
        let token_id = env.register_stellar_asset_contract_v2(token_admin).address();

        let contract_id = env.register(Stablecoin, ());
        let client = StablecoinClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let alice = Address::generate(&env);
        let bob = Address::generate(&env);

        client.initialize(&admin, &token_id);

        // Neither alice nor bob is on the allowlist — transfer must error.
        let result = client.try_transfer(&alice, &bob, &100_i128);
        assert!(result.is_err());
    }

    #[test]
    fn transfer_allowed_when_both_allowlisted() {
        let env = Env::default();
        env.mock_all_auths();

        let token_admin = Address::generate(&env);
        let sac = env.register_stellar_asset_contract_v2(token_admin);
        let token_id = sac.address();

        let contract_id = env.register(Stablecoin, ());
        let client = StablecoinClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let alice = Address::generate(&env);
        let bob = Address::generate(&env);

        client.initialize(&admin, &token_id);
        client.add_to_allowlist(&admin, &alice);
        client.add_to_allowlist(&admin, &bob);

        let sac_client = soroban_sdk::token::StellarAssetClient::new(&env, &token_id);
        sac_client.mint(&alice, &1000_i128);

        client.transfer(&alice, &bob, &100_i128);

        let token_client = soroban_sdk::token::Client::new(&env, &token_id);
        assert_eq!(token_client.balance(&bob), 100_i128);
    }
}
