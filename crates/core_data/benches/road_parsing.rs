use criterion::{black_box, criterion_group, criterion_main, Criterion};
use core_data::prelude::*;

fn benchmark_coordinate_creation(c: &mut Criterion) {
    c.bench_function("coordinate_creation", |b| {
        b.iter(|| {
            let coord = Coordinate::new(black_box(44.25), black_box(-76.5));
            black_box(coord)
        })
    });
}

fn benchmark_road_creation(c: &mut Criterion) {
    let coords = vec![
        Coordinate::new(44.2, -76.5).unwrap(),
        Coordinate::new(44.21, -76.51).unwrap(),
        Coordinate::new(44.22, -76.52).unwrap(),
    ];
    
    let attributes = RoadAttributes {
        name: Some("Test Street".to_string()),
        highway_type: HighwayType::Primary,
        lanes: Some(4),
        maxspeed: Some(50),
        ..Default::default()
    };
    
    c.bench_function("road_creation", |b| {
        b.iter(|| {
            let road = Road::new(
                black_box(123),
                black_box(coords.clone()),
                black_box(attributes.clone())
            );
            black_box(road)
        })
    });
}

fn benchmark_highway_type_conversion(c: &mut Criterion) {
    let highway_types = vec![
        "motorway", "trunk", "primary", "secondary", "tertiary",
        "residential", "service", "footway", "cycleway", "path", "track"
    ];
    
    c.bench_function("highway_type_conversion", |b| {
        b.iter(|| {
            for highway_type in &highway_types {
                let ht = HighwayType::from(black_box(*highway_type));
                black_box(ht);
            }
        })
    });
}

criterion_group!(
    benches,
    benchmark_coordinate_creation,
    benchmark_road_creation,
    benchmark_highway_type_conversion
);
criterion_main!(benches);
