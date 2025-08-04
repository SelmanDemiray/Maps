# Kingston Street Visualizer

A Rust GUI application for visualizing all streets and roads in Kingston, Ontario using OpenStreetMap data.

## Features

- 🗺️ **Offline-first visualization** of Kingston's road network
- 🎨 **Color-coded streets** by highway type, lanes, speed limits
- 🔄 **Incremental updates** via Geofabrik daily diffs
- 🖱️ **Interactive pan/zoom** with detailed road attribute tooltips
- ⚡ **Pure Rust performance** with iced GUI framework

## Architecture

```
street_visualizer_Kingston/
├── crates/
│   ├── osm_import/     # Data download and processing
│   ├── core_data/      # Domain types and data models  
│   ├── ui_app/         # GUI application
│   └── tests_integration/ # End-to-end tests
├── data/               # Local OSM data storage
├── config/             # Style and configuration files
└── docs/               # Additional documentation
```

## Quick Start

### Linux Development
1. **Build the workspace:**
   ```bash
   cargo build --release
   ```

2. **Import Kingston data:**
   ```bash
   cargo run --bin osm_import -- download --region kingston
   ```

3. **Launch the GUI:**
   ```bash
   cargo run --bin ui_app
   ```

### Cross-Compilation for Windows (from Linux)
1. **Install Windows targets:**
   ```bash
   ./scripts/setup_cross_compile.sh
   ```

2. **Build for Windows:**
   ```bash
   cargo build --release --target x86_64-pc-windows-gnu
   ```

3. **Package for distribution:**
   ```bash
   ./scripts/package_windows.sh
   ```

## Platform Support

- **Linux**: Native development and runtime
- **Windows**: Cross-compiled from Linux (x86_64)
- **macOS**: Native compilation (not cross-compiled)

## Data Sources

- **Base data:** [Geofabrik Canada](https://download.geofabrik.de/north-america/canada.html)
- **Updates:** Daily .osc.gz diff files from Geofabrik
- **Filtering:** Only `way[highway=*]` elements with associated tags

## Configuration

Edit `config/styles.json` to customize road colors and rendering:

```json
{
  "highway_colors": {
    "motorway": "#e66",
    "trunk": "#f93", 
    "primary": "#fd4",
    "residential": "#ccc"
  },
  "lane_width_scaling": true,
  "speed_limit_colors": true
}
```

## Development

- **Code formatting:** `cargo fmt --all`
- **Linting:** `cargo clippy --workspace --all-targets`
- **Benchmarks:** `cargo bench`
- **Cross-compile tests:** `cargo test --workspace --target x86_64-pc-windows-gnu`

## Contributing

1. Follow the modular crate structure
2. Add unit tests for new functionality
3. Update integration tests for user-facing changes
4. Document public APIs with `cargo doc`
5. Test cross-compilation before submitting PRs
