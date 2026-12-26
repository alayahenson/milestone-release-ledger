#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,
    Beneficiary,
    Total,
    Released,
    Milestones,
    Done(u32),
}

#[contract]
pub struct MilestoneVault;

#[contractimpl]
impl MilestoneVault {
    pub fn init(env: Env, admin: Address, beneficiary: Address, total: i128, milestones: u32) {
        admin.require_auth();
        assert!(total > 0 && milestones > 0);
        let s = env.storage().instance();
        assert!(!s.has(&DataKey::Admin), "already init");
        s.set(&DataKey::Admin, &admin);
        s.set(&DataKey::Beneficiary, &beneficiary);
        s.set(&DataKey::Total, &total);
        s.set(&DataKey::Released, &0i128);
        s.set(&DataKey::Milestones, &milestones);
    }

    pub fn release(env: Env, admin: Address, index: u32) -> i128 {
        admin.require_auth();
        let s = env.storage().instance();
        let stored: Address = s.get(&DataKey::Admin).unwrap();
        assert!(admin == stored, "not admin");
        let milestones: u32 = s.get(&DataKey::Milestones).unwrap();
        assert!(index < milestones, "bad index");
        assert!(!s.has(&DataKey::Done(index)), "already released");
        let total: i128 = s.get(&DataKey::Total).unwrap();
        let released: i128 = s.get(&DataKey::Released).unwrap();
        let amount = if index + 1 == milestones {
            total - released
        } else {
            total / milestones as i128
        };
        s.set(&DataKey::Done(index), &true);
        s.set(&DataKey::Released, &(released + amount));
        amount
    }

    pub fn status(env: Env) -> (i128, i128, u32) {
        let s = env.storage().instance();
        (
            s.get(&DataKey::Total).unwrap_or(0),
            s.get(&DataKey::Released).unwrap_or(0),
            s.get(&DataKey::Milestones).unwrap_or(0),
        )
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env};

    fn setup(total: i128, milestones: u32) -> (Env, Address, MilestoneVaultClient<'static>) {
        let env = Env::default();
        env.mock_all_auths();
        let id = env.register(MilestoneVault, ());
        let client = MilestoneVaultClient::new(&env, &id);
        let admin = Address::generate(&env);
        let beneficiary = Address::generate(&env);
        client.init(&admin, &beneficiary, &total, &milestones);
        (env, admin, client)
    }

    #[test]
    fn rounding_last_records_remainder() {
        let (_env, admin, client) = setup(100, 3);
        assert_eq!(client.release(&admin, &0), 33);
        assert_eq!(client.release(&admin, &1), 33);
        assert_eq!(client.release(&admin, &2), 34);
        assert_eq!(client.status(), (100, 100, 3));
    }

    #[test]
    #[should_panic]
    fn duplicate_release_rejected() {
        let (_env, admin, client) = setup(100, 2);
        client.release(&admin, &0);
        client.release(&admin, &0);
    }

    #[test]
    #[should_panic]
    fn non_admin_release_rejected() {
        let (env, _admin, client) = setup(100, 2);
        let stranger = Address::generate(&env);
        client.release(&stranger, &0);
    }
}
