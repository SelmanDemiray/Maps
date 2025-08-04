use clap::{Parser, Subcommand};
use log::info;

mod downloader;
mod parser;
mod diff_applier;
mod result;

use result::Result;

#[derive(Parser)]
#[command(name = "osm_import")]
#[command(about = "Import and process OSM data for Kingston street visualization")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Download initial OSM data for Kingston
    Download {
        #[arg(short, long, default_value = "kingston")]
        region: String,
        #[arg(short, long, default_value = "./data")]
        output_dir: String,
    },
    /// Parse OSM PBF file and extract road data
    Parse {
        #[arg(short, long)]
        input_file: String,
        #[arg(short, long, default_value = "./data/kingston.db")]
        database: String,
    },
    /// Apply OSM diff files to update data
    Update {
        #[arg(short, long, default_value = "./data")]
        data_dir: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Download { region, output_dir } => {
            info!("Downloading OSM data for region: {}", region);
            downloader::download_region_data(&region, &output_dir).await?;
        }
        Commands::Parse { input_file, database } => {
            info!("Parsing OSM data from: {}", input_file);
            parser::parse_osm_file(&input_file, &database)?;
        }
        Commands::Update { data_dir } => {
            info!("Updating OSM data in: {}", data_dir);
            diff_applier::apply_updates(&data_dir).await?;
        }
    }
    
    Ok(())
}
