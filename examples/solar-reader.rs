use std::fs;
use clap::Parser;
use persisted_hm::solar::Planet;
use rkyv::rancor::Error;
use shared_memory::*;

type SolarSystem = Vec<Planet>;

#[derive(Parser)]
#[command(name = "solar-reader")]
#[command(about = "Read solar system data from shared memory")]
#[command(version = "0.1.0")]
struct Args {
    /// Shared memory name (will look for .id file)
    #[arg(short, long, default_value = "solar_system_shm")]
    shm_name: String,

    /// Verbose output
    #[arg(short, long)]
    verbose: bool,

    /// Show detailed planet info
    #[arg(short, long)]
    details: bool,

    /// Planet index to show details for (if details flag is set)
    #[arg(short, long)]
    planet: Option<usize>,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    if args.verbose {
        println!("Reading from shared memory: {}", args.shm_name);
    }

    // Read the OS ID from file
    let os_id_path = format!("{}.id", args.shm_name);
    let os_id = fs::read_to_string(&os_id_path)
        .map_err(|e| anyhow::anyhow!("Failed to read OS ID from {}: {}", os_id_path, e))?;

    if args.verbose {
        println!("Using OS ID: {}", &os_id);
    }

    // Open existing shared memory
    let shmem = ShmemConf::new().os_id(&os_id).open()?;

    if args.verbose {
        println!("Opened shared memory segment: {} bytes", shmem.len());
    }

    // Read data from shared memory
    let solar_system: SolarSystem = unsafe {
        let ptr = shmem.as_ptr();
        
        // Read the size first
        let data_size = std::ptr::read(ptr as *const u64) as usize;
        
        if args.verbose {
            println!("Data size: {} bytes", data_size);
        }

        // Read the actual data
        let data_ptr = ptr.add(8);
        let data_slice = std::slice::from_raw_parts(data_ptr, data_size);
        
        // Deserialize
        rkyv::from_bytes::<SolarSystem, Error>(&data_slice)?
    };

    // Display the data
    println!("🌌 Solar System Data (from shared memory)");
    println!("==========================================");
    println!("Total planets: {}", solar_system.len());

    if args.details {
        if let Some(planet_idx) = args.planet {
            // Show specific planet
            if let Some(planet) = solar_system.get(planet_idx) {
                println!("\n🪐 Planet {}: {}", planet_idx, planet.name);
                println!("   Type: {:?}", planet.planet_type);
                println!("   Moons: {}", planet.moons);
                // Add more planet fields as needed
            } else {
                println!("❌ Planet index {} not found", planet_idx);
            }
        } else {
            // Show all planets with details
            for (i, planet) in solar_system.iter().enumerate() {
                println!("\n🪐 Planet {}: {}", i, planet.name);
                println!("   Type: {:?}", planet.planet_type);
                println!("   Moons: {}", planet.moons);
                // Add more planet fields as needed
            }
        }
    } else {
        // Just list planet names
        for (i, planet) in solar_system.iter().enumerate() {
            println!("  {}. {}", i, planet.name);
        }
    }

    println!("\n✅ Successfully read solar system from shared memory!");

    Ok(())
}