use crate::result::{Result, Error};
use reqwest::Client;
use std::path::Path;
use std::process::Command;
use tokio::fs;
use log::{info, warn};

pub async fn apply_updates(data_dir: &str) -> Result<()> {
    let state_file = Path::new(data_dir).join("state.txt");
    let pbf_file = Path::new(data_dir).join("ontario-latest.osm.pbf");
    
    if !state_file.exists() || !pbf_file.exists() {
        return Err(Error::DiffApplication(
            "Missing state file or PBF file for updates".to_string()
        ));
    }
    
    info!("Checking for available updates...");
    
    // Read current state
    let current_state = read_state_file(&state_file).await?;
    info!("Current state: {}", current_state);
    
    // Download and apply available diffs
    let client = Client::new();
    apply_diffs_since_state(&client, data_dir, &current_state).await?;
    
    info!("Update process completed");
    Ok(())
}

async fn read_state_file(path: &Path) -> Result<String> {
    let content = fs::read_to_string(path).await?;
    
    // Parse state.txt format to extract sequence number
    for line in content.lines() {
        if line.starts_with("sequenceNumber=") {
            return Ok(line.split('=').nth(1).unwrap_or("0").to_string());
        }
    }
    
    Ok("0".to_string())
}

async fn apply_diffs_since_state(
    client: &Client,
    data_dir: &str,
    current_state: &str
) -> Result<()> {
    // This is a simplified implementation
    // In practice, you would:
    // 1. Query Geofabrik for available diffs since current_state
    // 2. Download each .osc.gz file
    // 3. Use osmium apply-changes to apply them to the PBF
    // 4. Update the state file
    
    info!("Checking for diffs newer than state {}", current_state);
    
    // Example: try to download one diff file
    let diff_url = "https://download.geofabrik.de/north-america/canada/ontario-updates/000/001/001.osc.gz";
    let diff_path = Path::new(data_dir).join("latest.osc.gz");
    
    match download_diff(client, diff_url, &diff_path).await {
        Ok(_) => {
            info!("Downloaded diff file");
            apply_diff_to_pbf(data_dir, &diff_path).await?;
        }
        Err(e) => {
            warn!("No new diffs available: {}", e);
        }
    }
    
    Ok(())
}

async fn download_diff(client: &Client, url: &str, path: &Path) -> Result<()> {
    let response = client.get(url).send().await?;
    
    if !response.status().is_success() {
        return Err(Error::Download(format!("HTTP {}: {}", response.status(), url)));
    }
    
    let content = response.bytes().await?;
    fs::write(path, content).await?;
    
    Ok(())
}

async fn apply_diff_to_pbf(data_dir: &str, diff_path: &Path) -> Result<()> {
    let pbf_path = Path::new(data_dir).join("ontario-latest.osm.pbf");
    let output_path = Path::new(data_dir).join("ontario-updated.osm.pbf");
    
    info!("Applying diff using osmium...");
    
    // Execute osmium apply-changes command
    let output = Command::new("osmium")
        .arg("apply-changes")
        .arg(&pbf_path)
        .arg(diff_path)
        .arg("-o")
        .arg(&output_path)
        .output()?;
    
    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr);
        return Err(Error::DiffApplication(format!("osmium failed: {}", error)));
    }
    
    // Replace old file with updated one (fixed async)
    fs::rename(&output_path, &pbf_path).await?;
    
    info!("Successfully applied diff to PBF file");
    Ok(())
}
