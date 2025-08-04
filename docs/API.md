# API Documentation

## Core Data Types

### `Coordinate`

Represents a geographic coordinate in WGS84 format.

```rust
pub struct Coordinate {
    pub lat: f64,  // Latitude: -90.0 to 90.0
    pub lon: f64,  // Longitude: -180.0 to 180.0
}
```

**Example:**
```rust
let kingston_city_hall = Coordinate::new(44.2312, -76.4860)?;
```

### `HighwayType`

OSM highway classification with Kingston-relevant types.

```rust
pub enum HighwayType {
    Motorway,     // 401, major highways
    Trunk,        // Highway 2, Highway 15
    Primary,      // Princess St, King St
    Secondary,    // Division St, Bath Rd
    Tertiary,     // Local arterials
    Residential,  // Neighborhood streets
    Service,      // Parking lots, driveways
    Footway,      // Sidewalks, pedestrian paths
    Cycleway,     // Dedicated bike lanes
    Path,         // Multi-use trails
    Track,        // Unpaved roads
    Other(String), // Any other highway type
}
```

### `RoadAttributes`

Complete set of road properties extracted from OSM tags.

```rust
pub struct RoadAttributes {
    pub name: Option<String>,        // "King Street East"
    pub highway_type: HighwayType,   // Primary, Residential, etc.
    pub lanes: Option<u8>,           // Number of lanes
    pub maxspeed: Option<u16>,       // Speed limit in km/h
    pub surface: Option<String>,     // "asphalt", "concrete", etc.
    pub oneway: bool,                // One-way restriction
    pub bridge: bool,                // Crosses water/road
    pub tunnel: bool,                // Underground passage
}
```

### `Road`

Complete road representation with geometry and attributes.

```rust
pub struct Road {
    pub id: i64,                      // OSM way ID
    pub geometry: Vec<Coordinate>,    // Road centerline points
    pub attributes: RoadAttributes,   // Road properties
    pub bbox: BoundingBox,           // Calculated bounding box
}
```

## Storage Interface

### `DataStore` Trait

Abstract interface for road data persistence.

```rust
pub trait DataStore {
    fn store_road(&mut self, road: &Road) -> Result<()>;
    fn store_roads(&mut self, roads: &[Road]) -> Result<()>;
    fn query_roads(&self, filter: &QueryFilter) -> Result<Vec<Road>>;
    fn road_count(&self) -> Result<usize>;
    fn clear(&mut self) -> Result<()>;
}
```

### `QueryFilter`

Flexible filtering for road queries.

```rust
pub struct QueryFilter {
    pub bbox: Option<BoundingBox>,              // Spatial bounds
    pub highway_types: Option<Vec<HighwayType>>, // Road type filter
    pub has_name: Option<bool>,                 // Named roads only
    pub min_lanes: Option<u8>,                  // Minimum lane count
    pub max_speed_range: Option<(u16, u16)>,    // Speed limit range
}
```

**Example:**
```rust
let filter = QueryFilter {
    bbox: Some(kingston_downtown_bbox),
    highway_types: Some(vec![
        HighwayType::Primary,
        HighwayType::Secondary,
    ]),
    has_name: Some(true),
    ..Default::default()
};

let roads = data_store.query_roads(&filter)?;
```

## Style Configuration

### `StyleConfig`

Configurable rendering styles for different road types.

```rust
pub struct StyleConfig {
    pub highway_colors: HashMap<String, [f32; 3]>,  // RGB colors
    pub lane_width_scaling: bool,                    // Scale by lanes
    pub speed_limit_colors: bool,                    // Color by speed
    pub base_stroke_width: f32,                      // Base line width
}
```

**Methods:**
- `get_highway_color(&self, highway_type: &HighwayType) -> Color`
- `get_stroke_width(&self, highway_type: &HighwayType) -> f32`
- `load_from_file(path: &str) -> Result<Self>`
- `save_to_file(&self, path: &str) -> Result<()>`

## Error Handling

### `core_data::Error`

Comprehensive error types for the core data operations.

```rust
pub enum Error {
    Io(std::io::Error),
    Serialization(serde_json::Error),
    Database(String),
    InvalidCoordinate { lat: f64, lon: f64 },
    InvalidHighwayType(String),
    NotFound(String),
}
```

### Result Type

All fallible operations return `Result<T>` where:
```rust
pub type Result<T> = std::result::Result<T, Error>;
```

## Usage Examples

### Loading Kingston Road Data

```rust
use core_data::prelude::*;

// Create data store
let mut store = SqliteStore::new("./data/kingston.db")?;

// Query major roads in downtown Kingston
let downtown_bbox = BoundingBox {
    min_lat: 44.22,
    min_lon: -76.52,
    max_lat: 44.24,
    max_lon: -76.47,
};

let filter = QueryFilter {
    bbox: Some(downtown_bbox),
    highway_types: Some(vec![
        HighwayType::Primary,
        HighwayType::Secondary,
        HighwayType::Tertiary,
    ]),
    ..Default::default()
};

let roads = store.query_roads(&filter)?;
println!("Found {} roads in downtown Kingston", roads.len());
```

### Custom Styling

```rust
// Load custom style configuration
let mut style = StyleConfig::load_from_file("./config/night_theme.json")?;

// Override motorway color to bright blue
style.highway_colors.insert(
    "motorway".to_string(),
    [0.2, 0.4, 1.0]  // Bright blue RGB
);

// Save modified configuration
style.save_to_file("./config/custom_styles.json")?;
```
