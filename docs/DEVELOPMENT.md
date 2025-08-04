# Development Guide

## Project Structure

The Kingston Street Visualizer follows a modular workspace architecture:

### Crate Overview

- **`core_data`**: Pure Rust library with domain types, no external dependencies
- **`osm_import`**: CLI tool for downloading and processing OSM data
- **`ui_app`**: GUI application using the iced framework
- **`tests_integration`**: End-to-end testing across all crates

### Key Design Principles

1. **Offline-first**: All functionality works without internet connectivity
2. **Modular**: Clean separation between data processing, storage, and UI
3. **Performance**: Efficient parsing and rendering of large datasets
4. **Extensible**: Easy to add new highway types, styles, and features
5. **Cross-platform**: Linux development, Windows deployment

## Development Workflow

### Initial Setup

```bash
# Clone and build
git clone <repository>
cd street_visualizer_Kingston
cargo build --workspace

# Download and process Kingston data
cargo run --bin osm_import download --region kingston
cargo run --bin osm_import parse --input-file ./data/ontario-latest.osm.pbf

# Launch the GUI
cargo run --bin ui_app
```

### Cross-Compilation for Windows

```bash
# Set up cross-compilation environment
./scripts/setup_cross_compile.sh

# Build for Windows (GUI-only, no console window)
cargo build --release --target x86_64-pc-windows-gnu

# Package for distribution
./scripts/package_windows.sh

# Test cross-compiled binaries (requires wine)
wine target/x86_64-pc-windows-gnu/release/osm_import.exe --help
wine target/x86_64-pc-windows-gnu/release/ui_app.exe
```

**Note**: The Windows GUI application (`ui_app.exe`) is configured to run without showing a console window. Logging output is redirected to `street_visualizer.log` file in the application directory.

### Code Quality

```bash
# Format code
cargo fmt --all

# Run linting
cargo clippy --workspace --all-targets

# Run all tests
cargo test --workspace

# Cross-compile tests
cargo test --target x86_64-pc-windows-gnu --workspace

# Run benchmarks
cargo bench --workspace
```

### Adding New Features

1. **Domain types**: Add to `core_data/src/models.rs`
2. **OSM parsing**: Extend `osm_import/src/parser.rs`
3. **UI components**: Create new modules in `ui_app/src/app/`
4. **Styling**: Modify `config/styles.json` or `StyleConfig`

### Testing Strategy

- **Unit tests**: In each crate's `src/` modules
- **Integration tests**: In `tests_integration/src/lib.rs`
- **Benchmarks**: In `crates/*/benches/`
- **Cross-platform tests**: Test both native and cross-compiled builds
- **Manual testing**: Use the GUI with real Kingston data

## Cross-Compilation Details

### Supported Targets

- **Linux**: Native development platform
- **Windows**: Cross-compiled from Linux using MinGW-w64
  - Primary: `x86_64-pc-windows-gnu` (64-bit)
  - Secondary: `i686-pc-windows-gnu` (32-bit)

### Dependencies

#### Linux Host Requirements
```bash
# Ubuntu/Debian
sudo apt-get install mingw-w64 pkg-config

# Fedora
sudo dnf install mingw64-gcc mingw32-gcc pkg-config

# Arch Linux
sudo pacman -S mingw-w64-gcc pkg-config
```

#### Rust Targets
```bash
rustup target add x86_64-pc-windows-gnu
rustup target add i686-pc-windows-gnu
```

### Build Configuration

The project uses `.cargo/config.toml` for cross-compilation settings:

```toml
[target.x86_64-pc-windows-gnu]
linker = "x86_64-w64-mingw32-gcc"
ar = "x86_64-w64-mingw32-ar"

[env]
CC_x86_64_pc_windows_gnu = "x86_64-w64-mingw32-gcc"
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = "x86_64-w64-mingw32-gcc"
```

### Troubleshooting Cross-Compilation

#### Common Issues

1. **Missing MinGW**: Install `mingw-w64` package
2. **Linker errors**: Verify linker paths in `.cargo/config.toml`
3. **SQLite bundled build**: Ensure `bundled` feature is enabled
4. **GUI dependencies**: Some Linux GUI libs may need Windows equivalents

#### Debug Commands

```bash
# Verbose build output
cargo build --target x86_64-pc-windows-gnu -v

# Check available targets
rustup target list --installed

# Verify cross-compiler
x86_64-w64-mingw32-gcc --version

# Test minimal build
cargo check --target x86_64-pc-windows-gnu
```

## Architecture Decisions

### Why iced for GUI?

- Pure Rust, no external runtime dependencies
- Excellent canvas support for map rendering
- Responsive design and good performance
- Active development and community
- Good cross-compilation support

### Why SQLite for storage?

- Embedded database, no server required
- Excellent spatial indexing capabilities
- Cross-platform compatibility
- Efficient for read-heavy workloads
- Bundled build works with cross-compilation

### Error Handling Strategy

- Each crate defines its own `Error` enum
- Use `thiserror` for structured error types
- Convert between error types at crate boundaries
- Always provide context for user-facing errors

## Performance Considerations

### Map Rendering

- Use canvas caching to avoid re-rendering unchanged areas
- Implement spatial indexing for road visibility checks
- Consider level-of-detail rendering for different zoom levels

### Data Processing

- Stream OSM parsing to handle large files
- Batch database operations for efficiency
- Use lazy loading for road geometry

### Memory Usage

- Store coordinates as f64 for precision
- Consider compression for stored geometry data
- Implement road filtering to reduce memory footprint

### Cross-Platform Performance

- Test performance on both Linux and Windows
- Profile memory usage across platforms
- Consider platform-specific optimizations

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make changes following the coding standards
4. Add tests for new functionality
5. Test cross-compilation for Windows
6. Update documentation as needed
7. Submit a pull request

### Coding Standards

- Follow Rust naming conventions
- Use `cargo fmt` for consistent formatting
- Address all `cargo clippy` warnings
- Write documentation for public APIs
- Include examples in doc comments
- Test cross-compilation before merging
