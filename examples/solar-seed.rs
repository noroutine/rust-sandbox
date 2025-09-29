use std::{fs::File, io::Write};

use clap::Parser;
use heed::{
    Database, EnvOpenOptions,
    types::{SerdeRmp, Str},
};
use memmap2::Mmap;
use persisted_hm::solar::*;
use rkyv::rancor::Error;

type SolarSystem = Vec<Planet>;

#[derive(Parser)]
#[command(name = env!("CARGO_BIN_NAME"))]
#[command(about = "A solar system seed tool")]
#[command(version = env!("CARGO_PKG_VERSION"))]
struct Args {
    /// Output file name
    #[arg(short, long, default_value = "solar-system.map")]
    mmap_filename: String,

    /// Output file name for db
    #[arg(short, long, default_value = "solar-system.lmdb")]
    lmdb_name: String,

    /// Verbose output
    #[arg(short, long)]
    verbose: bool,
}

// Example usage with rkyv serialization
fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    if args.verbose {
        println!("Using output file: {}", args.mmap_filename);
    }

    let planets = create_solar_system();

    // Try serializing just one planet first
    let earth = &planets.2;
    let bytes = rkyv::to_bytes::<Error>(earth)?;
    if args.verbose {
        println!("Serialized Earth into {} bytes", bytes.len());
    }

    let deserialized: Planet = rkyv::from_bytes::<Planet, Error>(&bytes)?;
    if args.verbose {
        println!("Deserialized: {}", deserialized.name);
    }

    // If that works, try an array instead of Vec
    let solar_system: SolarSystem = vec![
        planets.0, planets.1, planets.2, planets.3, planets.4, planets.5, planets.6, planets.7,
    ];

    let solar_bytes = rkyv::to_bytes::<Error>(&solar_system)?;
    if args.verbose {
        println!(
            "Serialized {} planets as array into {} bytes",
            solar_system.len(),
            solar_bytes.len()
        );
    }
    // Write to planets.map file
    let mut file = File::create(&args.mmap_filename)?;
    file.write_all(&solar_bytes)?;
    file.flush()?;
    if args.verbose {
        println!("Written serialized data to {}", &args.mmap_filename);
    }

    // Verify we can read it back
    let file_bytes_read = std::fs::read(&args.mmap_filename)?;

    let file = File::open(&args.mmap_filename)?;
    let file_bytes_mmap = unsafe { Mmap::map(&file) }?;
    assert_eq!(file_bytes_read[..], file_bytes_mmap[..]);

    let deserialized: SolarSystem = rkyv::from_bytes::<SolarSystem, Error>(&file_bytes_mmap)?;

    if args.verbose {
        println!("First planet: {}", deserialized[0].name);
        println!("Earth has {} moons", deserialized[2].moons);
        println!("Jupiter is a {:?}", deserialized[4].planet_type);
    }

    // Open db, create if doesn't exist
    std::fs::create_dir_all(&args.lmdb_name)?;
    let env = unsafe { EnvOpenOptions::new().open(&args.lmdb_name)? };

    // We open the default unnamed database
    let mut wtxn = env.write_txn()?;
    // let db: Database<Str, U32<byteorder::NativeEndian>> = env.create_database(&mut wtxn, None)?;
    let db: Database<Str, SerdeRmp<Planet>> = env.create_database(&mut wtxn, None)?;

    if args.verbose {
        println!("Opened db at: {}", &args.lmdb_name);
    }

    // We open a write transaction
    for planet in solar_system.iter() {
        if args.verbose {
            println!(" ...storing {}", &planet.name);
        }

        db.put(&mut wtxn, &planet.name, &planet)?;
    }

    wtxn.commit()?;

    // We open a read transaction to check if those values are now available
    let rtxn = env.read_txn()?;

    let ret = db.get(&rtxn, "Earth")?;
    let earth = solar_system[2].clone();
    assert_eq!(ret, Some(earth));

    let ret = db.get(&rtxn, "earth")?;
    assert_eq!(ret, None);

    if args.verbose {
        println!("Stored planets in db");
    }

    Ok(())
}
