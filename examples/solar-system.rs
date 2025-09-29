use std::fs::File;

use std::path::Path;
use std::time::Duration;

use clap::Parser;
use heed::{
    types::{SerdeRmp, Str}, Database, EnvOpenOptions
};
use memmap2::Mmap;
use rust_sandbox::solar::Planet;
use rkyv::rancor::Error;
use shared_memory::*;

type SolarSystem = Vec<Planet>;

#[derive(Parser)]
#[command(name = "solar-system")]
#[command(about = "Load solar system data into shared memory")]
#[command(version = "0.1.0")]
struct Args {
    /// Input rkyv file name
    #[arg(short, long, default_value = "solar-system.map")]
    mmap_filename: String,

    /// Input file name for db
    #[arg(short, long, default_value = "solar-system.lmdb")]
    lmdb_name: String,

    /// Shared memory name
    #[arg(short, long, default_value = "solar_system_shm")]
    shm_name: String,

    /// Verbose output
    #[arg(short, long)]
    verbose: bool,

    /// Keep running (otherwise exits immediately after loading)
    #[arg(short, long)]
    keep_alive: bool,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    if args.verbose {
        println!("Loading solar system from: {}", args.mmap_filename);
        println!("Shared memory name: {}", args.shm_name);
    }

    // Load the rkyv data
    let file = File::open(&args.mmap_filename)?;
    let file_bytes_mmap = unsafe { Mmap::map(&file) }?;
    let deserialized: SolarSystem = rkyv::from_bytes::<SolarSystem, Error>(&file_bytes_mmap)?;

    if args.verbose {
        println!("Loaded {} planets", deserialized.len());
        if !deserialized.is_empty() {
            println!("First planet: {}", deserialized[0].name);
        }
    }

    let data_size = file_bytes_mmap.len();

    if args.verbose {
        println!("Raw data size: {} bytes", data_size);
    }

    // Create shared memory segment
    // We'll store the size first (8 bytes), then the data
    let total_size = 8 + data_size;

    let shmem = ShmemConf::new().size(total_size).create()?;
    // reopen
    let os_id = shmem.get_os_id();
    let shmem = ShmemConf::new().os_id(&os_id).open()?;

    if args.verbose {
        println!(
            "Created shared memory segment: requested {} bytes, allocated {} bytes",
            total_size,
            shmem.len()
        );
    }

    // Write data to shared memory
    unsafe {
        let ptr = shmem.as_ptr();

        // Write the size first (as u64)
        std::ptr::write(ptr as *mut u64, data_size as u64);

        // Write the actual data
        let data_ptr = ptr.add(8);
        std::ptr::copy_nonoverlapping(file_bytes_mmap.as_ptr(), data_ptr, data_size);
    }

    // do the same but from db
    if Path::new(&args.lmdb_name).exists() {
        // Open db
        let env = unsafe { EnvOpenOptions::new().open(&args.lmdb_name)? };

        // We open the default unnamed database
        let mut wtxn = env.write_txn()?;
        // let db: Database<Str, U32<byteorder::NativeEndian>> = env.create_database(&mut wtxn, None)?;
        let db: Database<Str, SerdeRmp<Planet>> = env.create_database(&mut wtxn, None)?;

        if args.verbose {
            println!("Opened db at: {}", &args.lmdb_name);
        }

        let rtxn = env.read_txn()?;
        let db_size = db.len(&rtxn).unwrap_or(0);

        if db_size > 0 {
            if args.verbose {
                println!("{} planets in db", db_size);
            }

            // let solar_system: Vec<Planet> = db
            //     .iter(&rtxn)?
            //     .map(|result| result.map(|(_, planet)| planet))
            //     .collect::<Result<Vec<_>, _>>()?;

            let mut solar_system = Vec::<Planet>::with_capacity(db_size as usize);
            for result in db.iter(&rtxn)? {
                let (key, planet): (&str, Planet) = result?;
                if args.verbose {
                    println!("Found planet: {} - {:?}", key, planet.planet_type);
                }
                solar_system.push(planet);
            }

            let rkyv_bytes = rkyv::to_bytes::<Error>(&solar_system)
                .map_err(|_| anyhow::anyhow!("rkyv serialization failed"))?;

            let rkyv_bytes_size = rkyv_bytes.len();
            // Write data to shared memory
            unsafe {
                let ptr = shmem.as_ptr();

                // Write the size first (as u64)
                std::ptr::write(ptr as *mut u64, rkyv_bytes_size as u64);

                // Write the actual data
                let data_ptr = ptr.add(8);
                std::ptr::copy_nonoverlapping(rkyv_bytes.as_ptr(), data_ptr, rkyv_bytes_size);
            }
        }
    } else {
        if args.verbose {
            println!("db does not exist at: {}", &args.lmdb_name);
        }
    }

    // Save the shared memory OS identifier for other processes
    let os_id = shmem.get_os_id();
    std::fs::write(format!("{}.id", args.shm_name), os_id)?;

    if args.verbose {
        println!(
            "Data loaded to shared memory.\nShared memory OS ID {} saved to {}.id",
            os_id, args.shm_name
        );
    }

    if args.keep_alive {
        println!("Keeping shared memory alive... Press Ctrl+C to exit");
        loop {
            std::thread::sleep(Duration::from_secs(1));
        }
    } else {
        println!("Exiting, use --keep-alive to keep shared memory alive...");
    }

    Ok(())
}
