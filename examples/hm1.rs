use std::collections::HashMap;

#[derive(Debug, Clone)]
struct Planet {
    name: String,
    solar_distance: f64,
}

fn main() {
    let (mercury_ref, venus_ref, earth_ref, mars_ref) = (
        &Planet {
            name: String::from("Mercury"),
            solar_distance: 0.4,
        },
        &Planet {
            name: String::from("Venus"),
            solar_distance: 0.7,
        },
        &Planet {
            name: String::from("Earth"),
            solar_distance: 1.0,
        },
        &Planet {
            name: String::from("Mars"),
            solar_distance: 1.5,
        },
    );

    let (mercury, venus, earth, mars, jupiter, saturn, uranus, neptune) = (
        Planet {
            name: String::from("Mercury"),
            solar_distance: 0.39,
        },
        Planet {
            name: String::from("Venus"),
            solar_distance: 0.72,
        },
        Planet {
            name: String::from("Earth"),
            solar_distance: 1.00,
        },
        Planet {
            name: String::from("Mars"),
            solar_distance: 1.52,
        },
        Planet {
            name: String::from("Jupiter"),
            solar_distance: 5.20,
        },
        Planet {
            name: String::from("Saturn"),
            solar_distance: 9.54,
        },
        Planet {
            name: String::from("Uranus"),
            solar_distance: 19.20,
        },
        Planet {
            name: String::from("Neptune"),
            solar_distance: 30.05,
        },
    );

    let jupiter2 = jupiter.clone();
    drop(jupiter2.name);
    let jupiter_solar_distance = jupiter2.solar_distance;
    println!("Jupiter AU: {}", jupiter_solar_distance);

    let mut solar_distance_v1 = HashMap::from([
        (mercury.name.clone(), mercury.clone()),
        (venus.name.clone(), venus.clone()),
        (earth.name.clone(), earth.clone()),
        (mars.name.clone(), mars.clone()),
    ]);
    let mars_out = solar_distance_v1.remove("Mars").unwrap().name;
    drop(mars_out); 

    let solar_distance_v2 = HashMap::from([
        (mercury_ref.name.as_str(), mercury_ref),
        (venus_ref.name.as_str(), venus_ref),
        (earth_ref.name.as_str(), earth_ref),
        (mars_ref.name.as_str(), mars_ref),
    ]);

    let planets_v3 = vec![mercury, venus, earth, mars];

    let solar_distance_v3: HashMap<&str, &Planet> = planets_v3
        .iter()
        .map(|planet| (planet.name.as_str(), planet))
        .collect();

    // drop(planets_v3);

    // let solar_distance = HashMap::from([
    //     (mercury.name.as_str(), mercury),
    //     (venus.name.as_str(), venus),
    //     (earth.name.as_str(), earth),
    //     (mars.name.as_str(), mars),
    // ]);

    let mut phm = HashMap::new();
    phm.insert("fruit", "Banana");
    phm.insert("veggie", "Potato");

    println!("{:?}", solar_distance_v3.get("Earth").unwrap());
}
