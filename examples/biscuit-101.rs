use biscuit_auth::{Biscuit, KeyPair, error, macros::*};

fn create_token(root: &KeyPair) -> Result<Biscuit, error::Token> {
    let user_id = "1234";
    // the authority block can be built from a datalog snippet
    // the snippet is parsed at compile-time, efficient building
    // code is generated
    let mut authority = biscuit!(
        r#"
      // parameters can directly reference in-scope variables
      user({user_id});

      // parameters can be manually supplied as well
      right({user_id}, "file1", {operation});
      "#,
        operation = "read",
    );

    // it is possible to modify a builder by adding a datalog snippet
    authority = biscuit_merge!(authority, r#"check if operation("read");"#);

    authority.root_key_id(1).build(&root)
}

fn main() -> anyhow::Result<()> {
    let root_keypair = KeyPair::new();
    println!("public key: {}", &root_keypair.public().to_string());
    println!(
        "private key: {}",
        &root_keypair.private().to_prefixed_string()
    );
    let token = create_token(&root_keypair).unwrap();
    println!("token {}", token.to_base64().unwrap());
    println!("root kid: {:?}", token.root_key_id().unwrap());
    let rev_ids = token
        .revocation_identifiers()
        .iter()
        .map(|id| (id.len(), hex::encode(id)) )
        .collect::<Vec<(usize, String)>>();

    println!("revocation id: {:?}", rev_ids) ;
    Ok(())
}
