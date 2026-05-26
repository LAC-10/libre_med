#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Symbol, log};

// Struct to represent a medical voucher asset rule tracking parameters.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Voucher {
    pub patient: Address,
    pub amount: i128,
    pub expires_ledger: u32,
    pub is_spent: bool,
}

// Storage keys for contract state segregation.
#[contracttype]
pub enum DataKey {
    Admin,           // Government authority address
    TokenAsset,      // Stablecoin currency address (e.g. USDC / Digital Peso)
    Voucher(Symbol), // Map of unique Voucher IDs to voucher configurations
}

#[contract]
pub struct LibreMedContract;

#[contractimpl]
impl LibreMedContract {
    
    /// Initializes the medical router contract with a government administrator and underlying currency token.
    pub fn initialize(env: Env, admin: Address, token_asset: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("Contract is already initialized");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::TokenAsset, &token_asset);
    }

    /// Issues a non-transferable digital health voucher token to a verified patient's record.
    /// Can only be invoked by the authorized government administrator account.
    pub fn issue_voucher(env: Env, voucher_id: Symbol, patient: Address, amount: i128, duration_ledgers: u32) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();

        let key = DataKey::Voucher(voucher_id.clone());
        if env.storage().persistent().has(&key) {
            panic!("Voucher ID already exists");
        }

        if amount <= 0 {
            panic!("Voucher payout configuration must be positive");
        }

        let expires_ledger = env.ledger().sequence() + duration_ledgers;
        let voucher = Voucher {
            patient,
            amount,
            expires_ledger,
            is_spent: false,
        };

        env.storage().persistent().set(&key, &voucher);
        log!(&env, "Voucher issued successfully", voucher_id);
    }

    /// Executed by an accredited pharmacy to instantly process medicine payout, settle fiat, and burn the voucher.
    pub fn claim_medicine(env: Env, voucher_id: Symbol, pharmacy: Address) {
        // Enforce that the pharmacy terminal caller signatures are verified
        pharmacy.require_auth();

        let key = DataKey::Voucher(voucher_id.clone());
        if !env.storage().persistent().has(&key) {
            panic!("Requested medical voucher does not exist");
        }

        let mut voucher: Voucher = env.storage().persistent().get(&key).unwrap();
        
        if voucher.is_spent {
            panic!("Security alert: Voucher has already been spent");
        }

        if env.ledger().sequence() > voucher.expires_ledger {
            panic!("Voucher validity window has expired");
        }

        // Update the contract state immediately to prevent re-entrancy attack patterns
        voucher.is_spent = true;
        env.storage().persistent().set(&key, &voucher);

        // Fetch the stablecoin environment parameters
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        let token_asset: Address = env.storage().instance().get(&DataKey::TokenAsset).unwrap();

        // Perform programmatic cross-contract transfer using Stellar token standard interface
        // This transfers stablecoin funds from the government treasury directly into the pharmacy's account
        let client = soroban_sdk::token::Client::new(&env, &token_asset);
        client.transfer(&admin, &pharmacy, &voucher.amount);

        log!(&env, "Voucher processed. Stablecoin instantly routed to pharmacy", voucher.amount);
    }

    /// Helper view function to check remaining state status of a specific voucher token.
    pub fn get_voucher(env: Env, voucher_id: Symbol) -> Voucher {
        let key = DataKey::Voucher(voucher_id);
        if !env.storage().persistent().has(&key) {
            panic!("Voucher not found");
        }
        env.storage().persistent().get(&key).unwrap()
    }
}