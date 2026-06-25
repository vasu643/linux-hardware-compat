use crate::device::{DeviceInfo, DMIInfo, CPUInfo, MemoryInfo};
use crate::utils;
use log::{info, warn};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Serialize, Deserialize)]
pub struct HardwareInventory {
    pub timestamp: String,
    pub devices: Vec<DeviceInfo>,
    pub dmi: Option<DMIInfo>,
    pub cpu: Option<CPUInfo>,
    pub memory: Option<MemoryInfo>,
    pub statistics: HashMap<String, usize>,
}

impl HardwareInventory {
    pub fn new() -> Self {
        HardwareInventory {
            timestamp: chrono::Local::now().to_rfc3339(),
            devices: Vec::new(),
            dmi: None,
            cpu: None,
            memory: None,
            statistics: HashMap::new(),
        }
    }

    pub fn scan_pci_devices(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        info!("[*] Scanning PCI devices...");
        let pci_base = "/sys/bus/pci/devices";
        
        if !Path::new(pci_base).exists() {
            warn!("PCI devices path not found: {}", pci_base);
            return Ok(());
        }

        for entry in fs::read_dir(pci_base)? {
            let entry = entry?;
            let path = entry.path();
            
            if let Ok(device) = self.parse_pci_device(&path) {
                info!("  Found: {} {} ({}:{})", 
                    device.vendor, device.device, 
                    device.vendor_id, device.device_id
                );
                self.devices.push(device);
            }
        }

        let pci_count = self.devices.len();
        self.statistics.insert("pci_devices".to_string(), pci_count);
        info!("[✓] Found {} PCI devices", pci_count);
        Ok(())
    }

    fn parse_pci_device(&self, path: &std::path::Path) -> Result<DeviceInfo, Box<dyn std::error::Error>> {
        let vendor_id = utils::read_sysfs_string(&path.join("vendor").to_string_lossy().to_string())?
            .trim_start_matches("0x")
            .to_lowercase();
        let device_id = utils::read_sysfs_string(&path.join("device").to_string_lossy().to_string())?
            .trim_start_matches("0x")
            .to_lowercase();
        let class = utils::read_sysfs_string(&path.join("class").to_string_lossy().to_string())?
            .trim_start_matches("0x")
            .to_lowercase();

        let vendor = utils::get_pci_vendor_name(&vendor_id);
        let device_name = utils::get_pci_device_name(&vendor_id, &device_id);

        let address = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string();

        let driver = utils::read_sysfs_string(&path.join("driver/module").to_string_lossy().to_string())
            .ok()
            .and_then(|p| {
                std::path::Path::new(&p)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .map(|s| s.to_string())
            });

        Ok(DeviceInfo::new(
            "PCI".to_string(),
            "pci".to_string(),
            address,
            vendor,
            vendor_id,
            device_name,
            device_id,
            class,
        )
        .with_driver("kernel".to_string(), driver.unwrap_or_default()))
    }

    pub fn scan_usb_devices(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        info!("[*] Scanning USB devices...");
        let usb_base = "/sys/bus/usb/devices";
        
        if !Path::new(usb_base).exists() {
            warn!("USB devices path not found: {}", usb_base);
            return Ok(());
        }

        let mut usb_count = 0;
        for entry in fs::read_dir(usb_base)? {
            let entry = entry?;
            let path = entry.path();
            let file_name = path.file_name().unwrap_or_default();
            
            if let Some(name_str) = file_name.to_str() {
                if name_str.contains('-') && !name_str.starts_with('.') {
                    if let Ok(device) = self.parse_usb_device(&path) {
                        info!("  Found USB: {} {} ({}:{})", 
                            device.vendor, device.device,
                            device.vendor_id, device.device_id
                        );
                        self.devices.push(device);
                        usb_count += 1;
                    }
                }
            }
        }

        self.statistics.insert("usb_devices".to_string(), usb_count);
        info!("[✓] Found {} USB devices", usb_count);
        Ok(())
    }

    fn parse_usb_device(&self, path: &std::path::Path) -> Result<DeviceInfo, Box<dyn std::error::Error>> {
        let vendor_id = utils::read_sysfs_string(&path.join("idVendor").to_string_lossy().to_string())?
            .to_lowercase();
        let device_id = utils::read_sysfs_string(&path.join("idProduct").to_string_lossy().to_string())?
            .to_lowercase();
        let manufacturer = utils::read_sysfs_string(&path.join("manufacturer").to_string_lossy().to_string())
            .unwrap_or_else(|_| "Unknown".to_string());
        let product = utils::read_sysfs_string(&path.join("product").to_string_lossy().to_string())
            .unwrap_or_else(|_| "Unknown Product".to_string());

        let address = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string();

        Ok(DeviceInfo::new(
            "USB".to_string(),
            "usb".to_string(),
            address,
            manufacturer,
            vendor_id,
            product,
            device_id,
            "ffff00".to_string(), // Placeholder class
        ))
    }

    pub fn scan_dmi_info(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        info!("[*] Scanning DMI info...");
        let dmi_base = "/sys/class/dmi/id";
        
        if !Path::new(dmi_base).exists() {
            warn!("DMI path not found: {}", dmi_base);
            return Ok(());
        }

        let system_manufacturer = utils::read_sysfs_string(&format!("{}/sys_vendor", dmi_base))
            .unwrap_or_else(|_| "Unknown".to_string());
        let system_product_name = utils::read_sysfs_string(&format!("{}/product_name", dmi_base))
            .unwrap_or_else(|_| "Unknown".to_string());
        let system_version = utils::read_sysfs_string(&format!("{}/product_version", dmi_base))
            .unwrap_or_else(|_| "Unknown".to_string());
        let board_manufacturer = utils::read_sysfs_string(&format!("{}/board_vendor", dmi_base))
            .unwrap_or_else(|_| "Unknown".to_string());
        let board_product_name = utils::read_sysfs_string(&format!("{}/board_name", dmi_base))
            .unwrap_or_else(|_| "Unknown".to_string());
        let bios_vendor = utils::read_sysfs_string(&format!("{}/bios_vendor", dmi_base))
            .unwrap_or_else(|_| "Unknown".to_string());
        let bios_version = utils::read_sysfs_string(&format!("{}/bios_version", dmi_base))
            .unwrap_or_else(|_| "Unknown".to_string());
        let bios_date = utils::read_sysfs_string(&format!("{}/bios_date", dmi_base))
            .unwrap_or_else(|_| "Unknown".to_string());

        self.dmi = Some(DMIInfo {
            system_manufacturer,
            system_product_name,
            system_version,
            board_manufacturer,
            board_product_name,
            bios_vendor,
            bios_version,
            bios_date,
        });

        if let Some(dmi) = &self.dmi {
            info!("[✓] DMI: {} {}", dmi.system_manufacturer, dmi.system_product_name);
        }
        Ok(())
    }

    pub fn scan_cpu_info(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        info!("[*] Scanning CPU info...");
        
        let cpuinfo = fs::read_to_string("/proc/cpuinfo")?;
        let mut vendor_id = String::new();
        let mut model_name = String::new();
        let mut flags = Vec::new();

        for line in cpuinfo.lines() {
            if line.starts_with("vendor_id") {
                vendor_id = line.split(':').nth(1).unwrap_or("").trim().to_string();
            }
            if line.starts_with("model name") {
                model_name = line.split(':').nth(1).unwrap_or("").trim().to_string();
            }
            if line.starts_with("flags") && flags.is_empty() {
                flags = line
                    .split(':')
                    .nth(1)
                    .unwrap_or("")
                    .split_whitespace()
                    .map(|s| s.to_string())
                    .collect();
            }
        }

        let cpu_count = num_cpus::get();
        self.cpu = Some(CPUInfo {
            vendor: vendor_id,
            model: model_name,
            cores: cpu_count as u32,
            threads: cpu_count as u32,
            flags,
        });

        if let Some(cpu) = &self.cpu {
            info!("[✓] CPU: {} ({} cores)", cpu.model, cpu.cores);
        }
        Ok(())
    }

    pub fn scan_storage_devices(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        info!("[*] Scanning storage devices...");
        
        let mut storage_count = 0;
        for entry in fs::read_dir("/sys/block")? {
            let entry = entry?;
            let path = entry.path();
            let device_name = path.file_name().unwrap_or_default();
            
            if let Some(name_str) = device_name.to_str() {
                if !name_str.starts_with("loop") && !name_str.starts_with("dm-") {
                    if let Ok(device) = self.parse_storage_device(&path) {
                        info!("  Found storage: {}", device.device);
                        self.devices.push(device);
                        storage_count += 1;
                    }
                }
            }
        }

        self.statistics.insert("storage_devices".to_string(), storage_count);
        info!("[✓] Found {} storage devices", storage_count);
        Ok(())
    }

    fn parse_storage_device(&self, path: &std::path::Path) -> Result<DeviceInfo, Box<dyn std::error::Error>> {
        let device_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string();

        let device_path = format!("/sys/block/{}/device", device_name);
        let size_kb = utils::read_sysfs_string(&format!("/sys/block/{}/size", device_name))
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0);

        Ok(DeviceInfo::new(
            "Storage".to_string(),
            "block".to_string(),
            device_name.clone(),
            "Storage Device".to_string(),
            "0000".to_string(),
            format!("Block Device ({} KB)", size_kb),
            "0000".to_string(),
            "0180".to_string(), // Storage class
        ))
    }

    pub fn save_to_json(&self, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        let json = serde_json::to_string_pretty(self)?;
        fs::write(path, json)?;
        Ok(())
    }

    pub fn print_summary(&self) {
        info!("\n=== Hardware Inventory Summary ===");
        info!("Timestamp: {}", self.timestamp);
        
        if let Some(dmi) = &self.dmi {
            info!("System: {} {}", dmi.system_manufacturer, dmi.system_product_name);
        }
        
        if let Some(cpu) = &self.cpu {
            info!("CPU: {} ({} cores)", cpu.model, cpu.cores);
        }
        
        let gpu_count = self.devices.iter().filter(|d| d.class == "0300").count();
        let net_count = self.devices.iter().filter(|d| d.class == "0200").count();
        let audio_count = self.devices.iter().filter(|d| d.class == "0401").count();
        
        info!("Devices: {} GPU(s), {} Network, {} Audio", gpu_count, net_count, audio_count);
        info!("Statistics: {:?}", self.statistics);
        info!("================================\n");
    }
}
