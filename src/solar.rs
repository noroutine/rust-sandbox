#[derive(rkyv::Archive, rkyv::Deserialize, rkyv::Serialize, serde::Deserialize, serde::Serialize, Debug, Clone, PartialEq)]
#[rkyv(compare(PartialEq), derive(Debug))]
pub struct Planet {
    pub name: String,
    pub solar_distance: f64,       // AU (Astronomical Units)
    pub radius: f64,               // km
    pub mass: f64,                 // kg (×10^24)
    pub orbital_period: f64,       // Earth days
    pub rotation_period: f64,      // Earth hours
    pub temperature: f64,          // Kelvin (average surface temperature)
    pub moons: u16,               // Number of known moons
    pub has_rings: bool,
    pub atmosphere: Vec<String>,   // Major atmospheric components
    pub planet_type: PlanetType,
}

#[derive(rkyv::Archive, rkyv::Deserialize, rkyv::Serialize, serde::Deserialize, serde::Serialize, Debug, Clone, PartialEq)]
#[rkyv(compare(PartialEq), derive(Debug))]
pub enum PlanetType {
    Terrestrial,    // Rocky planets
    GasGiant,       // Jupiter, Saturn
    IceGiant,       // Uranus, Neptune
}

pub fn create_solar_system() -> (Planet, Planet, Planet, Planet, Planet, Planet, Planet, Planet) {
    let mercury = Planet {
        name: String::from("Mercury"),
        solar_distance: 0.39,
        radius: 2439.7,
        mass: 0.330,
        orbital_period: 87.97,
        rotation_period: 1407.6,
        temperature: 440.0,
        moons: 0,
        has_rings: false,
        atmosphere: vec![String::from("Oxygen"), String::from("Sodium"), String::from("Hydrogen")],
        planet_type: PlanetType::Terrestrial,
    };

    let venus = Planet {
        name: String::from("Venus"),
        solar_distance: 0.72,
        radius: 6051.8,
        mass: 4.87,
        orbital_period: 224.7,
        rotation_period: -5832.5, // Retrograde rotation
        temperature: 737.0,
        moons: 0,
        has_rings: false,
        atmosphere: vec![String::from("Carbon Dioxide"), String::from("Nitrogen")],
        planet_type: PlanetType::Terrestrial,
    };

    let earth = Planet {
        name: String::from("Earth"),
        solar_distance: 1.00,
        radius: 6371.0,
        mass: 5.97,
        orbital_period: 365.26,
        rotation_period: 24.0,
        temperature: 288.0,
        moons: 1,
        has_rings: false,
        atmosphere: vec![String::from("Nitrogen"), String::from("Oxygen"), String::from("Argon")],
        planet_type: PlanetType::Terrestrial,
    };

    let mars = Planet {
        name: String::from("Mars"),
        solar_distance: 1.52,
        radius: 3389.5,
        mass: 0.642,
        orbital_period: 686.98,
        rotation_period: 24.6,
        temperature: 210.0,
        moons: 2,
        has_rings: false,
        atmosphere: vec![String::from("Carbon Dioxide"), String::from("Nitrogen"), String::from("Argon")],
        planet_type: PlanetType::Terrestrial,
    };

    let jupiter = Planet {
        name: String::from("Jupiter"),
        solar_distance: 5.20,
        radius: 69911.0,
        mass: 1898.0,
        orbital_period: 4332.59,
        rotation_period: 9.9,
        temperature: 165.0,
        moons: 95, // As of 2023
        has_rings: true,
        atmosphere: vec![String::from("Hydrogen"), String::from("Helium")],
        planet_type: PlanetType::GasGiant,
    };

    let saturn = Planet {
        name: String::from("Saturn"),
        solar_distance: 9.54,
        radius: 58232.0,
        mass: 568.0,
        orbital_period: 10759.22,
        rotation_period: 10.7,
        temperature: 134.0,
        moons: 146, // As of 2023
        has_rings: true,
        atmosphere: vec![String::from("Hydrogen"), String::from("Helium")],
        planet_type: PlanetType::GasGiant,
    };

    let uranus = Planet {
        name: String::from("Uranus"),
        solar_distance: 19.20,
        radius: 25362.0,
        mass: 86.8,
        orbital_period: 30688.5,
        rotation_period: -17.2, // Retrograde rotation
        temperature: 76.0,
        moons: 28,
        has_rings: true,
        atmosphere: vec![String::from("Hydrogen"), String::from("Helium"), String::from("Methane")],
        planet_type: PlanetType::IceGiant,
    };

    let neptune = Planet {
        name: String::from("Neptune"),
        solar_distance: 30.05,
        radius: 24622.0,
        mass: 102.0,
        orbital_period: 60182.0,
        rotation_period: 16.1,
        temperature: 72.0,
        moons: 16,
        has_rings: true,
        atmosphere: vec![String::from("Hydrogen"), String::from("Helium"), String::from("Methane")],
        planet_type: PlanetType::IceGiant,
    };

    (mercury, venus, earth, mars, jupiter, saturn, uranus, neptune)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_planet_creation() {
        let (mercury, venus, earth, _mars, jupiter, saturn,_uranus, _neptune) = create_solar_system();
        
        assert_eq!(mercury.name, "Mercury");
        assert_eq!(earth.moons, 1);
        assert_eq!(jupiter.planet_type, PlanetType::GasGiant);
        assert!(saturn.has_rings);
        assert_eq!(venus.rotation_period < 0.0, true); // Retrograde rotation
    }
}