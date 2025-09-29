use std::collections::HashMap;

#[derive(Debug, Clone)]
struct Planet {
    name: String,
    solar_distance: f64,
}

fn main() {
    println!("=== UNDERSTANDING REFERENCE COPYING ===\n");

    let planets = vec![
        Planet {
            name: String::from("Mercury"),
            solar_distance: 0.4,
        },
        Planet {
            name: String::from("Venus"),
            solar_distance: 0.7,
        },
    ];

    println!("1. What happens in the working version:");
    let planet_ref = &planets[0];  // This is &Planet
    
    println!("   planet_ref points to: {:p}", planet_ref);
    println!("   planet_ref = {:?}", planet_ref);
    
    // Now let's see what happens when we create the tuple
    let name_ref = planet_ref.name.as_str();  // This is &str
    let same_planet_ref = planet_ref;         // This copies the REFERENCE, not the data
    
    println!("\n2. Creating the tuple components:");
    println!("   name_ref (&str) = {:?} (points into the String)", name_ref);
    println!("   same_planet_ref (&Planet) = {:p} (same pointer as planet_ref)", same_planet_ref);
    
    println!("\n   ✅ Both name_ref and same_planet_ref are just POINTERS!");
    println!("   ✅ Copying a pointer is cheap and allowed in Rust");
    
    let tuple = (name_ref, same_planet_ref);
    println!("   tuple = {:?}", tuple);

    println!("\n=== WHAT GETS COPIED VS MOVED ===\n");
    
    // Let's demonstrate what types can be copied
    println!("3. Types and their copy behavior:");
    
    let number: i32 = 42;
    let number_copy = number;  // i32 implements Copy
    println!("   i32: {} and {} (both usable after 'copy')", number, number_copy);
    
    let reference: &Planet = &planets[0];
    let reference_copy = reference;  // &T implements Copy for any T
    println!("   &Planet: {:p} and {:p} (both usable after 'copy')", reference, reference_copy);
    
    let string: String = String::from("Hello");
    // let string_copy = string;  // ❌ String does NOT implement Copy - this would be a move
    let string_ref1: &str = string.as_str();
    let string_ref2: &str = string_ref1;  // &str implements Copy
    println!("   &str: '{}' and '{}' (both usable after 'copy')", string_ref1, string_ref2);
    
    println!("\n=== THE BROKEN VERSION ANALYSIS ===\n");
    
    let mercury = Planet {
        name: String::from("Mercury"),
        solar_distance: 0.4,
    };
    
    println!("4. Why (mercury.name.as_str(), mercury) fails:");
    println!("   mercury lives at: {:p}", &mercury);
    
    // This is what Rust sees happening:
    println!("\n   Step 1: mercury.name.as_str()");
    let borrowed_name = mercury.name.as_str();  // Borrow from mercury
    println!("   - Creates &str that points into mercury.name");
    println!("   - mercury is now borrowed (cannot be moved)");
    
    println!("\n   Step 2: mercury (in the tuple)");
    println!("   - Tries to MOVE the entire Planet struct");
    println!("   - ❌ But mercury is borrowed! Cannot move borrowed data");
    
    // This would fail:
    // let broken_tuple = (borrowed_name, mercury);  // Error!
    
    println!("\n=== REFERENCE COMPARISON ===\n");
    
    println!("5. Vector version - what actually gets 'used twice':");
    let planet_from_vec = &planets[0];  // &Planet (8 bytes on 64-bit)
    
    println!("   Original data (Planet struct): Lives in vector, ~32+ bytes");
    println!("   Reference 1 (&str): {:p} -> points to String inside Planet", planet_from_vec.name.as_str());
    println!("   Reference 2 (&Planet): {:p} -> points to entire Planet", planet_from_vec);
    
    println!("\n   What gets 'copied' into the HashMap:");
    println!("   - Key: 8-byte pointer to string data");
    println!("   - Value: 8-byte pointer to Planet struct");
    println!("   - Total copied: ~16 bytes of pointers");
    println!("   - Original data: Still lives in the vector, untouched");
    
    // Create the working HashMap
    let working_map: HashMap<&str, &Planet> = planets
        .iter()
        .map(|planet| (planet.name.as_str(), planet))
        .collect();
    
    println!("\n   HashMap contents:");
    for (key, value) in &working_map {
        println!("   '{}' -> Planet at {:p}", key, *value);
    }
    
    println!("\n=== KEY TAKEAWAY ===");
    println!("• References (&T) implement the Copy trait");
    println!("• Copying a reference just copies the pointer (8 bytes)");
    println!("• The actual data stays in its original location");
    println!("• You can have many references to the same data");
    println!("• But you cannot move data that has active references to it");
}