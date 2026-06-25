use std::fs;
use serde::{Deserialize, Serialize};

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
    pub platform_data: Option<std::collections::HashMap<String, String>>,
}
