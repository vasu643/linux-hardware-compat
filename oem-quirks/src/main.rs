use log::info;
use oem_quirksd::QuirksDaemon;
use std::path::Path;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();

    info!("oem-quirksd v0.1.0 starting...");

    // Initialize the daemon
    let mut daemon = QuirksDaemon::new()?;

    // Load quirks configuration
    let quirks_file = "/etc/hwcompat/oem-quirks.yaml";
    if Path::new(quirks_file).exists() {
        daemon.load_quirks(quirks_file)?;
    } else {
        info!("Quirks file not found at {}, using defaults", quirks_file);
    }

    // Find matching quirks for this system
    let matching_quirks = daemon.find_matching_quirks();
    info!("[✓] Found {} matching OEM quirks", matching_quirks.len());

    // Apply the quirks
    daemon.apply_quirks(matching_quirks).await?;

    info!("[✓] oem-quirksd initialization complete");
    Ok(())
}
