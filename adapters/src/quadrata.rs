use soroban_sdk::{contract, contractimpl, symbol_short, Address, Env, Symbol};
use soroban_compliance_primitives::{Attestation, AttestationStatus};

const PROVIDER: Symbol = symbol_short!("QUADRATA");
const TTL: u64 = 86_400;
const KEY_ADMIN: Symbol = symbol_short!("ADMIN");

fn attestation_key(_env: &Env, subject: &Address) -> (Symbol, Address) {
    (symbol_short!("ATT"), subject.clone())
}

/// Quadrata issues on-chain passport NFTs on EVM chains; this adapter
/// accepts a relayer-submitted proof of a valid Quadrata passport and
/// writes the equivalent attestation on Soroban.
#[contract]
pub struct QuadrataAdapter;

#[contractimpl]
impl QuadrataAdapter {
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&KEY_ADMIN) {
            panic!("already initialized");
        }
        env.storage().instance().set(&KEY_ADMIN, &admin);
    }

    /// Relayer submits the result of verifying a Quadrata passport proof.
    /// `passport_valid` — true if the passport exists and is not revoked.
    /// `aml_pass`       — true if AML attribute is set on the passport.
    pub fn fulfill(
        env: Env,
        relayer: Address,
        subject: Address,
        passport_valid: bool,
        aml_pass: bool,
    ) {
        relayer.require_auth();
        let admin: Address = env.storage().instance().get(&KEY_ADMIN).unwrap();
        if relayer != admin {
            panic!("unauthorized");
        }

        let status = if passport_valid && aml_pass {
            AttestationStatus::Approved
        } else {
            AttestationStatus::Rejected
        };

        let att = Attestation {
            subject: subject.clone(),
            status,
            provider: PROVIDER,
            expires_at: env.ledger().timestamp() + TTL,
        };

        env.storage()
            .persistent()
            .set(&attestation_key(&env, &subject), &att);
    }

    pub fn request_attestation(env: Env, subject: Address) {
        subject.require_auth();
        env.events()
            .publish((symbol_short!("KYC_REQ"), PROVIDER), subject);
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
    fn rejected_when_aml_fails() {
        let env = Env::default();
        env.mock_all_auths();
        let id = env.register(QuadrataAdapter, ());
        let client = QuadrataAdapterClient::new(&env, &id);

        let admin = Address::generate(&env);
        let user = Address::generate(&env);
        client.initialize(&admin);
        client.fulfill(&admin, &user, &true, &false); // passport ok, AML fail

        let att = client.get_attestation(&user);
        assert_eq!(att.status, AttestationStatus::Rejected);
    }
}
