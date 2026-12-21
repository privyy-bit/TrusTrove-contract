use crate::{PoolContract, PoolContractClient};
soroban_sdk::{testutils::Addressable, Address, Env};

#[test]
fn test_withdraw_with_min_amount_success() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(PoolContract, ());
    let client = PoolContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let funding_token = soroban_sdk::token::Client::new(&env, &env.register_stellar_asset_contract(admin.clone()));

    client.initialize(&admin, &funding_token.address);

    let redeemer = Address::generate(&env);
    funding_token.mint(&redeemer, &1000);

    // Deposit into pool
    client.deposit(&redeemer, &1000);
    let shares = client.balance(&redeemer);
    assert!(shares > 0);

    let withdrawn = client.withdraw_with_min_amount(&redeemer, &shares, &1);
    assert!(withdrawn > 0);
    assert_eq!(client.balance(&redeemer), 0);
}

#[test]
#[should_panic(expected = "insufficient amount received")]
fn test_withdraw_with_min_amount_failure_leaves_state_unchanged() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(PoolContract, ());
    let client = PoolContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let funding_token = soroban_sdk::token::Client::new(&env, &env.register_stellar_asset_contract(admin.clone()));

    client.initialize(&admin, &funding_token.address);

    let redeemer = Address::generate(&env);
    funding_token.mint(&redeemer, &1000);

    client.deposit(&redeemer, &1000);
    let shares_before = client.balance(&redeemer);
    let token_balance_before = funding_token.balance(&redeemer);

    // Attempt to withdraw with an impossibly high minimum, should fail and revert storage/balances
    let _ = client.withdraw_with_min_amount(&redeemer, &shares_before, &999_999);

    // Assert state is unchanged
    assert_eq!(client.balance(&redeemer), shares_before);
    assert_eq!(funding_token.balance(&redeemer), token_balance_before);
}
