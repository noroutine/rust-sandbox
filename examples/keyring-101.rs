fn main() -> anyhow::Result<()> {
    use keyring::Entry;

    // Store a password
    let entry = Entry::new("my-app", "username")?;
    entry.set_password("my-secret-password")?;
    // This will show you which backend is active
    println!("Using backend: {:?}", entry);
    
    // Retrieve it later
    let password = entry.get_password()?;
    println!("{}", password);

    Ok(())
}
