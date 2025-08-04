//! Integration tests for the complete street visualization workflow

use core_data::prelude::*;
use std::path::Path;

#[tokio::test]
async fn test_complete_workflow() {
    // Create temporary directory for test data
    let temp_dir = tempfile::TempDir::new().expect("Failed to create temp directory");
    let data_path = temp_dir.path().to_str().unwrap();
    
    // Test data download (mocked)
    test_data_download(data_path).await;
    
    // Test data parsing
    test_data_parsing(data_path);
    
    // Test data storage and retrieval
    test_data_storage(data_path);
}

#[allow(dead_code)]
async fn test_data_download(data_path: &str) {
    // In a real test, we would download actual data
    // For now, create mock PBF file
    let pbf_path = Path::new(data_path).join("test.osm.pbf");
    std::fs::write(&pbf_path, b"mock pbf data").expect("Failed to write mock data");
    
    assert!(pbf_path.exists());
}

#[allow(dead_code)]
fn test_data_parsing(_data_path: &str) {
    // Test road attribute parsing
    let highway_type = HighwayType::from("primary");
    assert_eq!(highway_type, HighwayType::Primary);
}

#[allow(dead_code)]
fn test_data_storage(_data_path: &str) {
    // Test creating roads and basic operations
    let coord1 = Coordinate::new(44.25, -76.5).expect("Valid coordinate");
    let coord2 = Coordinate::new(44.26, -76.51).expect("Valid coordinate");
    
    let attributes = RoadAttributes {
        name: Some("Test Street".to_string()),
        highway_type: HighwayType::Residential,
        lanes: Some(2),
        maxspeed: Some(50),
        ..Default::default()
    };
    
    let road = Road::new(123, vec![coord1, coord2], attributes);
    
    assert_eq!(road.id, 123);
    assert_eq!(road.geometry.len(), 2);
    assert_eq!(road.attributes.name, Some("Test Street".to_string()));
}

#[test]
fn test_coordinate_bounds() {
    // Test coordinate validation
    assert!(Coordinate::new(44.25, -76.5).is_ok());
    assert!(Coordinate::new(91.0, 0.0).is_err());
    assert!(Coordinate::new(0.0, 181.0).is_err());
}

#[test]
fn test_highway_type_conversions() {
    let test_cases = vec![
        ("motorway", HighwayType::Motorway),
        ("trunk", HighwayType::Trunk),
        ("primary", HighwayType::Primary),
        ("residential", HighwayType::Residential),
        ("unknown_type", HighwayType::Other("unknown_type".to_string())),
    ];
    
    for (input, expected) in test_cases {
        assert_eq!(HighwayType::from(input), expected);
    }
}

#[test]
fn test_road_bbox_calculation() {
    let coords = vec![
        Coordinate::new(44.0, -76.0).unwrap(),
        Coordinate::new(44.5, -76.5).unwrap(),
        Coordinate::new(44.2, -76.8).unwrap(),
    ];
    
    let road = Road::new(1, coords, RoadAttributes::default());
    
    assert_eq!(road.bbox.min_lat, 44.0);
    assert_eq!(road.bbox.max_lat, 44.5);
    assert_eq!(road.bbox.min_lon, -76.8);
}
