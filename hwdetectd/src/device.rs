use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum DeviceType {
    GPU,
    NetworkAdapter,
    AudioCodec,
    StorageController,
    USB,
    Chipset,
    SystemManagement,
    Unknown(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub device_type: String,
    pub bus: String,
    pub address: String,
    pub vendor: String,
    pub vendor_id: String,
    pub device: String,
    pub device_id: String,
    pub driver: Option<String>,
    pub driver_module: Option<String>,
    pub class: String,
    pub subclass: Option<String>,
    pub revision: Option<String>,
    pub serializable: Option<String>,
    pub physical_slot: Option<String>,
    pub numa_node: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capabilities: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform_data: Option<HashMap<String, String>>,
}

impl DeviceInfo {
    pub fn new(
        device_type: String,
        bus: String,
        address: String,
        vendor: String,
        vendor_id: String,
        device: String,
        device_id: String,
        class: String,
    ) -> Self {
        DeviceInfo {
            device_type,
            bus,
            address,
            vendor,
            vendor_id,
            device,
            device_id,
            driver: None,
            driver_module: None,
            class,
            subclass: None,
            revision: None,
            serializable: None,
            physical_slot: None,
            numa_node: None,
            capabilities: None,
            platform_data: None,
        }
    }

    pub fn with_driver(mut self, driver: String, module: String) -> Self {
        self.driver = Some(driver);
        self.driver_module = Some(module);
        self
    }

    /// Check if this device is a known proprietary driver device
    pub fn requires_proprietary_driver(&self) -> bool {
        match self.vendor_id.as_str() {
            "10de" => true, // NVIDIA
            "8086" => {
                // Intel: Check specific classes
                self.class == "0300" // VGA Display
            }
            "1022" => {
                // AMD: Check if discrete GPU
                self.class == "0300" || self.class == "0380"
            }
            _ => false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DMIInfo {
    pub system_manufacturer: String,
    pub system_product_name: String,
    pub system_version: String,
    pub board_manufacturer: String,
    pub board_product_name: String,
    pub bios_vendor: String,
    pub bios_version: String,
    pub bios_date: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CPUInfo {
    pub vendor: String,
    pub model: String,
    pub cores: u32,
    pub threads: u32,
    pub flags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryInfo {
    pub total_kb: u64,
    pub available_kb: u64,
}
