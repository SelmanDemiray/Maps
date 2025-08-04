use serde::{Deserialize, Serialize};
use crate::error::{Error, Result};

/// Geographic coordinate (WGS84)
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Coordinate {
    pub lat: f64,
    pub lon: f64,
}

impl Coordinate {
    pub fn new(lat: f64, lon: f64) -> Result<Self> {
        if lat < -90.0 || lat > 90.0 || lon < -180.0 || lon > 180.0 {
            return Err(Error::InvalidCoordinate { lat, lon });
        }
        Ok(Self { lat, lon })
    }
}

/// Bounding box for spatial queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoundingBox {
    pub min_lat: f64,
    pub min_lon: f64,
    pub max_lat: f64, 
    pub max_lon: f64,
}

/// OSM highway classification
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HighwayType {
    Motorway,
    Trunk,
    Primary,
    Secondary,
    Tertiary,
    Residential,
    Service,
    Footway,
    Cycleway,
    Path,
    Track,
    Other(String),
}

impl From<&str> for HighwayType {
    fn from(s: &str) -> Self {
        match s {
            "motorway" => Self::Motorway,
            "trunk" => Self::Trunk,
            "primary" => Self::Primary,
            "secondary" => Self::Secondary,
            "tertiary" => Self::Tertiary,
            "residential" => Self::Residential,
            "service" => Self::Service,
            "footway" => Self::Footway,
            "cycleway" => Self::Cycleway,
            "path" => Self::Path,
            "track" => Self::Track,
            other => Self::Other(other.to_string()),
        }
    }
}

/// Road attributes extracted from OSM tags
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoadAttributes {
    pub name: Option<String>,
    pub highway_type: HighwayType,
    pub lanes: Option<u8>,
    pub maxspeed: Option<u16>,
    pub surface: Option<String>,
    pub oneway: bool,
    pub bridge: bool,
    pub tunnel: bool,
}

impl Default for RoadAttributes {
    fn default() -> Self {
        Self {
            name: None,
            highway_type: HighwayType::Other("unknown".to_string()),
            lanes: None,
            maxspeed: None,
            surface: None,
            oneway: false,
            bridge: false,
            tunnel: false,
        }
    }
}

/// Complete road representation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Road {
    pub id: i64,
    pub geometry: Vec<Coordinate>,
    pub attributes: RoadAttributes,
    pub bbox: BoundingBox,
}

impl Road {
    pub fn new(id: i64, geometry: Vec<Coordinate>, attributes: RoadAttributes) -> Self {
        let bbox = Self::calculate_bbox(&geometry);
        Self { id, geometry, attributes, bbox }
    }
    
    fn calculate_bbox(coords: &[Coordinate]) -> BoundingBox {
        let mut min_lat = f64::INFINITY;
        let mut max_lat = f64::NEG_INFINITY;
        let mut min_lon = f64::INFINITY;
        let mut max_lon = f64::NEG_INFINITY;
        
        for coord in coords {
            min_lat = min_lat.min(coord.lat);
            max_lat = max_lat.max(coord.lat);
            min_lon = min_lon.min(coord.lon);
            max_lon = max_lon.max(coord.lon);
        }
        
        BoundingBox { min_lat, min_lon, max_lat, max_lon }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_coordinate_validation() {
        assert!(Coordinate::new(45.0, -76.0).is_ok());
        assert!(Coordinate::new(91.0, 0.0).is_err());
        assert!(Coordinate::new(0.0, 181.0).is_err());
    }

    #[test]
    fn test_highway_type_conversion() {
        assert_eq!(HighwayType::from("motorway"), HighwayType::Motorway);
        assert_eq!(HighwayType::from("unknown"), HighwayType::Other("unknown".to_string()));
    }
}
