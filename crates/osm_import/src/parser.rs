use crate::result::{Result, Error};
use core_data::prelude::*;
use osmpbfreader::{OsmPbfReader, OsmObj};
use std::collections::HashMap;
use std::fs::File;
use log::{info, debug};

/// Kingston, Ontario bounding box (approximate)
const KINGSTON_BBOX: BoundingBox = BoundingBox {
    min_lat: 44.1,
    min_lon: -76.8,
    max_lat: 44.4,
    max_lon: -76.3,
};

pub fn parse_osm_file(input_path: &str, database_path: &str) -> Result<()> {
    info!("Opening OSM PBF file: {}", input_path);
    let file = File::open(input_path)?;
    let mut pbf_reader = OsmPbfReader::new(file);
    
    // First pass: collect all nodes within Kingston area
    let mut nodes = HashMap::new();
    let mut road_count = 0;
    
    info!("First pass: collecting nodes in Kingston area...");
    for obj in pbf_reader.iter() {
        let obj = obj.map_err(|e| Error::OsmParsing(e.to_string()))?;
        
        if let OsmObj::Node(node) = obj {
            if is_in_kingston(node.lat(), node.lon()) {
                nodes.insert(node.id.0, Coordinate::new(node.lat(), node.lon())?);
            }
        }
    }
    
    info!("Collected {} nodes", nodes.len());
    
    // Second pass: process ways that represent roads
    info!("Second pass: processing highway ways...");
    let file = File::open(input_path)?;
    let mut pbf_reader = OsmPbfReader::new(file);
    
    let mut roads = Vec::new();
    
    for obj in pbf_reader.iter() {
        let obj = obj.map_err(|e| Error::OsmParsing(e.to_string()))?;
        
        if let OsmObj::Way(way) = obj {
            if let Some(highway_tag) = way.tags.get("highway") {
                if let Some(road) = process_highway_way(&way, highway_tag, &nodes)? {
                    roads.push(road);
                    road_count += 1;
                    
                    if road_count % 1000 == 0 {
                        debug!("Processed {} roads", road_count);
                    }
                }
            }
        }
    }
    
    info!("Processed {} roads, storing to database...", roads.len());
    
    // Store in database (placeholder - will implement actual storage)
    store_roads_to_database(&roads, database_path)?;
    
    info!("Successfully imported {} roads to {}", roads.len(), database_path);
    Ok(())
}

fn is_in_kingston(lat: f64, lon: f64) -> bool {
    lat >= KINGSTON_BBOX.min_lat && lat <= KINGSTON_BBOX.max_lat &&
    lon >= KINGSTON_BBOX.min_lon && lon <= KINGSTON_BBOX.max_lon
}

fn process_highway_way(
    way: &osmpbfreader::Way,
    highway_tag: &str,
    nodes: &HashMap<i64, Coordinate>
) -> Result<Option<Road>> {
    // Extract geometry from node references
    let mut geometry = Vec::new();
    for node_id in &way.nodes {
        if let Some(coord) = nodes.get(&node_id.0) {
            geometry.push(*coord);
        }
    }
    
    // Skip ways with insufficient geometry or outside Kingston
    if geometry.len() < 2 {
        return Ok(None);
    }
    
    // Check if any part of the way is in Kingston
    let in_kingston = geometry.iter().any(|coord| {
        is_in_kingston(coord.lat, coord.lon)
    });
    
    if !in_kingston {
        return Ok(None);
    }
    
    // Extract road attributes from OSM tags
    let attributes = extract_road_attributes(&way.tags, highway_tag);
    
    let road = Road::new(way.id.0, geometry, attributes);
    Ok(Some(road))
}

fn extract_road_attributes(tags: &osmpbfreader::Tags, highway_tag: &str) -> RoadAttributes {
    RoadAttributes {
        name: tags.get("name").map(|s| s.to_string()),
        highway_type: HighwayType::from(highway_tag),
        lanes: tags.get("lanes").and_then(|s| s.parse().ok()),
        maxspeed: tags.get("maxspeed").and_then(|s| s.parse().ok()),
        surface: tags.get("surface").map(|s| s.to_string()),
        oneway: tags.get("oneway").map_or(false, |v| v == "yes"),
        bridge: tags.get("bridge").map_or(false, |v| v == "yes"),
        tunnel: tags.get("tunnel").map_or(false, |v| v == "yes"),
    }
}

fn store_roads_to_database(roads: &[Road], _database_path: &str) -> Result<()> {
    // Placeholder implementation - will connect to actual SQLite storage
    info!("Would store {} roads to database", roads.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kingston_bounds() {
        // Test coordinates within Kingston
        assert!(is_in_kingston(44.25, -76.5));
        // Test coordinates outside Kingston
        assert!(!is_in_kingston(45.0, -75.0));
    }

    #[test] 
    fn test_attribute_extraction() {
        let mut tags = osmpbfreader::Tags::new();
        tags.insert("name".to_string(), "King Street".to_string());
        tags.insert("lanes".to_string(), "2".to_string());
        tags.insert("maxspeed".to_string(), "50".to_string());
        
        let attrs = extract_road_attributes(&tags, "primary");
        
        assert_eq!(attrs.name, Some("King Street".to_string()));
        assert_eq!(attrs.lanes, Some(2));
        assert_eq!(attrs.maxspeed, Some(50));
        assert_eq!(attrs.highway_type, HighwayType::Primary);
    }
}
