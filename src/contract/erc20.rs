use ethers::contract::abigen;

abigen!(
    USDC,
    r#"[
        event Transfer(address indexed from, address indexed to, uint256 value)
    ]"#
);
