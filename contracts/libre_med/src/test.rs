#![cfg(test)]
use super::{LibreMedContract, LibreMedContractClient, Voucher};
use soroban_sdk::{testutils::{Address as _, Ledger}, Address, Env, Symbol};

// Simple mock token implementation for isolated testing parameters
mod token {
    soroban_sdk::contractimport!(file = "target/wasm32-unknown-unknown/release/soroban_token_contract.wasm", optional = true);
}

fn setup_test_environment(env: &Env) -> (LibreMedContractClient, Address, Address, Address) {
    let admin = Address::generate(env);
    let patient = Address::generate(env);
    let pharmacy = Address::generate(env);
    
    // Register the custom core smart contract
    let contract_id = env.register_contract(None, LibreMedContract);
    let client = LibreMedContractClient::new(env, &contract_id);
    
    // Register a mock token contract to simulate real stablecoin rails
    let token_id = env.register_stellar_asset_contract(admin.clone());
    
    // Initialize our application routing framework
    client.initialize(&admin, &token_id);
    
    (client, admin, patient, pharmacy)
}

#[test]
fn test_happy_path_end_to_end() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin, patient, pharmacy) = setup_test_environment(&env);
    let voucher_id = Symbol::new(&env, "VOUCH_001");

    // Issue voucher
    client.issue_voucher(&voucher_id, &patient, &5000_i128, &100_u32);

    // Assert initial active state before execution
    let voucher = client.get_voucher(&voucher_id);
    assert_eq!(voucher.is_spent, false);

    // Execute instant settlement route
    client.claim_medicine(&voucher_id, &pharmacy);

    // Verify voucher state is burned
    let updated_voucher = client.get_voucher(&voucher_id);
    assert_eq!(updated_voucher.is_spent, true);
}

#[test]
#[should_panic(expected = "Security alert: Voucher has already been spent")]
fn test_double_spend_failure_protection() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin, patient, pharmacy) = setup_test_environment(&env);
    let voucher_id = Symbol::new(&env, "VOUCH_002");

    client.issue_voucher(&voucher_id, &patient, &2500_i128, &100_u32);
    
    // First claim succeeds
    client.claim_medicine(&voucher_id, &pharmacy);
    
    // Second identical claim invocation must trigger contract halt protection rules
    client.claim_medicine(&voucher_id, &pharmacy);
}

#[test]
fn test_state_verification_matches_parameters() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin, patient, _pharmacy) = setup_test_environment(&env);
    let voucher_id = Symbol::new(&env, "VOUCH_003");

    env.ledger().set_sequence(1000);
    client.issue_voucher(&voucher_id, &patient, &750_i128, &50_u32);

    let voucher: Voucher = client.get_voucher(&voucher_id);
    assert_eq!(voucher.patient, patient);
    assert_eq!(voucher.amount, 750_i128);
    assert_eq!(voucher.expires_ledger, 1050_u32);
    assert_eq!(voucher.is_spent, false);
}

#[test]
#[should_panic(expected = "Voucher validity window has expired")]
fn test_expired_voucher_claim_failure() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin, patient, pharmacy) = setup_test_environment(&env);
    let voucher_id = Symbol::new(&env, "VOUCH_004");

    env.ledger().set_sequence(1000);
    client.issue_voucher(&voucher_id, &patient, &1200_i128, &10_u32); // Valid until ledger 1010

    // Fast-forward historical block time parameters past structural expiry block boundaries
    env.ledger().set_sequence(1015);

    // Call execution must trigger failure paths
    client.claim_medicine(&voucher_id, &pharmacy);
}

#[test]
#[should_panic(expected = "Voucher ID already exists")]
fn test_duplicate_voucher_issuance_prevention() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin, patient, _pharmacy) = setup_test_environment(&env);
    let voucher_id = Symbol::new(&env, "VOUCH_DUP");

    client.issue_voucher(&voucher_id, &patient, &1000_i128, &100_u32);
    
    // Attempting to re-issue using identical lookup identifiers must throw error exceptions
    client.issue_voucher(&voucher_id, &patient, &2000_i128, &100_u32);
}