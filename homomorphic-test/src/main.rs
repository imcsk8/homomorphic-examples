use tfhe::prelude::*;
use tfhe::{generate_keys, set_server_key, ConfigBuilder, FheUint32};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Configuration & Key Gen
    let config = ConfigBuilder::default().build();
    let (client_key, server_key) = generate_keys(config);

    // 2. Setup Server Key (for homomorphic operations)
    set_server_key(server_key);

    // 3. Encryption (Client side)
    let clear_a = 10u32;
    let clear_b = 32u32;
    let encrypted_a = FheUint32::try_encrypt(clear_a, &client_key)?;
    let encrypted_b = FheUint32::try_encrypt(clear_b, &client_key)?;

    // 4. Homomorphic Computation (Server side)
    // Operators are overloaded, so it looks like normal Rust math
    let encrypted_res = &encrypted_a + &encrypted_b;

    // 5. Decryption (Client side)
    let clear_res: u32 = encrypted_res.decrypt(&client_key);
    assert_eq!(clear_res, 42);

    println!("Result: {}", clear_res);
    Ok(())
}
