#![no_std]

use soroban_sdk::{contract, contractimpl, symbol_short, Address, Env, Symbol};
use soroban_compliance_primitives::{Attestation, AttestationStatus};

const PROVIDER: Symbol = symbol_short!("SMILE");
const TTL: u64 = 86_400;
const KEY_ADMIN: Symbol = symbol_short!("ADMIN");

fn attestation_key(_env: &Env, subject: &Address) -> (Symbol, Address) {
    (symbol_short!("ATT"), subject.clone())
}

#[contract]
pub struct SmileIdentityAdapter;

#[contractimpl]
impl SmileIdentityAdapter {
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&KEY_ADMIN) {
            panic!("already initialized");
        }
        env.storage().instance().set(&KEY_ADMIN, &admin);
    }

    /// Called by the oracle relayer with the Smile Identity verification result.
    pub fn fulfill(env: Env, relayer: Address, subject: Address, approved: bool) {
        relayer.require_auth();
        let admin: Address = env.storage().instance().get(&KEY_ADMIN).unwrap();
        if relayer != admin {
            panic!("unauthorized");
        }
        let status = if approved { AttestationStatus::Approved } else { AttestationStatus::Rejected };
        let att = Attestation {
            subject: subject.clone(),
            status,
            provider: PROVIDER,
            expires_at: env.ledger().timestamp() + TTL,
        };
        env.storage().persistent().set(&attestation_key(&env, &subject), &att);
    }

    /// Emits a KYC_REQ event; an off-chain relayer calls the Smile Identity API and then calls fulfill.
    pub fn request_attestation(env: Env, subject: Address) {
        subject.require_auth();
        env.events().publish((symbol_short!("KYC_REQ"), PROVIDER), subject);
    }

    pub fn get_attestation(env: Env, subject: Address) -> Attestation {
        env.storage()
            .persistent()
            .get(&attestation_key(&env, &subject))
            .unwrap_or(Attestation {
                subject: subject.clone(),
                status: AttestationStatus::Pending,
                provider: PROVIDER,
                expires_at: 0,
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::testutils::Address as _;
    use soroban_sdk::Env;

    #[test]
    fn fulfill_and_get() {
        let env = Env::default();
        env.mock_all_auths();
        let id = env.register(SmileIdentityAdapter, ());
        let client = SmileIdentityAdapterClient::new(&env, &id);

        let admin = Address::generate(&env);
        let user = Address::generate(&env);
        client.initialize(&admin);
        client.fulfill(&admin, &user, &true);

        let att = client.get_attestation(&user);
        assert_eq!(att.status, AttestationStatus::Approved);
    }
}
