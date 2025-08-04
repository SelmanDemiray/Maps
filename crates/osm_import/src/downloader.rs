use crate::result::{Result, Error};
use reqwest::Client;
use std::path::Path;
use tokio::fs;
use tokio::io::AsyncWriteExt;
use log::{info, warn};

const GEOFABRIK_BASE_URL: &str = "https://download.geofabrik.de/north-america/canada";

pub async fn download_region_data(_region: &str, output_dir: &str) -> Result<()> {
    fs::create_dir_all(output_dir).await?;
    
    let client = Client::new();
    
    // Download main PBF file
    let pbf_url = format!("{}/ontario-latest.osm.pbf", GEOFABRIK_BASE_URL);
    let pbf_path = Path::new(output_dir).join("ontario-latest.osm.pbf");
    
    info!("Downloading Ontario PBF data...");
    download_file(&client, &pbf_url, &pbf_path).await?;
    
    // Download state file for updates
    let state_url = format!("{}/ontario-updates/state.txt", GEOFABRIK_BASE_URL);
    let state_path = Path::new(output_dir).join("state.txt");
    
    info!("Downloading state file...");
    if let Err(e) = download_file(&client, &state_url, &state_path).await {
        warn!("Failed to download state file: {}", e);
    }
    
    info!("Download completed successfully");
    Ok(())
}

async fn download_file(client: &Client, url: &str, path: &Path) -> Result<()> {
    let response = client.get(url).send().await?;
    
    if !response.status().is_success() {
        return Err(Error::Download(format!("HTTP {}: {}", response.status(), url)));
    }
    
    let mut file = fs::File::create(path).await?;
    let content = response.bytes().await?;
    file.write_all(&content).await?;
    
    info!("Downloaded {} ({} bytes)", path.display(), content.len());
    Ok(())
}
