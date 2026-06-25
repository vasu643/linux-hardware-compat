use std::fs;
use std::path::Path;
use log::{info, warn, error};
use tokio::sync::RwLock;
use std::sync::Arc;

mod device;
mod udev_monitor;
mod inventory;
mod utils;

use device::{DeviceInfo, DeviceType};
use inventory::HardwareInventory;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();

    info!("hwdetectd v0.1.0 starting...");

    // Create state directory
    let state_dir = "/var/lib/hwdetect";
    fs::create_dir_all(state_dir)?;
    info!("State directory: {}", state_dir);

    // Initialize hardware inventory
    let mut inventory = HardwareInventory::new();
    
    // Perform initial scan
    info!("[*] Starting initial hardware scan...");
    inventory.scan_pci_devices()?;
    inventory.scan_usb_devices()?;
    inventory.scan_dmi_info()?;
    inventory.scan_cpu_info()?;
    inventory.scan_storage_devices()?;
    info!("[✓] Initial hardware scan complete");

    // Save initial inventory
    let state_path = format!("{}/state.json", state_dir);
    inventory.save_to_json(&state_path)?;
    info!("Saved inventory to: {}", state_path);

    // Print summary
    inventory.print_summary();

    // Start udev monitor for hot-plug events
    info!("[*] Starting udev monitor for hot-plug events...");
    let inventory_arc = Arc::new(RwLock::new(inventory));
    let monitor_arc = inventory_arc.clone();

    let monitor_handle = tokio::spawn(async move {
        if let Err(e) = udev_monitor::start_monitor(monitor_arc).await {
            error!("udev monitor error: {}", e);
        }
    });

    info!("[✓] hwdetectd initialized and running");
    
    // Keep the daemon running
    monitor_handle.await?;
    
    Ok(())
}
