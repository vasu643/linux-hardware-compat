use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriverPolicy {
    pub name: String,
    pub description: String,
    pub version: String,
    pub rules: Vec<PolicyRule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyRule {
    pub id: String,
    pub name: String,
    pub description: String,
    pub priority: i32,
    pub enabled: bool,
    pub matchers: DeviceMatcher,
    pub actions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceMatcher {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vendor_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vendor_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bus: Option<String>,
}

impl DeviceMatcher {
    pub fn new() -> Self {
        DeviceMatcher {
            vendor_id: None,
            device_id: None,
            vendor_name: None,
            device_name: None,
            device_type: None,
            class: None,
            bus: None,
        }
    }

    /// Check if a device matches this matcher's criteria
    pub fn matches(&self, device: &crate::DeviceInfo) -> bool {
        // Vendor ID match
        if let Some(ref vid) = self.vendor_id {
            if device.vendor_id.to_lowercase() != vid.to_lowercase() {
                return false;
            }
        }

        // Device ID match
        if let Some(ref did) = self.device_id {
            if device.device_id.to_lowercase() != did.to_lowercase() {
                return false;
            }
        }

        // Vendor name substring match
        if let Some(ref vname) = self.vendor_name {
            if !device.vendor.to_lowercase().contains(&vname.to_lowercase()) {
                return false;
            }
        }

        // Device name substring match
        if let Some(ref dname) = self.device_name {
            if !device.device.to_lowercase().contains(&dname.to_lowercase()) {
                return false;
            }
        }

        // Device type match
        if let Some(ref dtype) = self.device_type {
            if device.device_type.to_lowercase() != dtype.to_lowercase() {
                return false;
            }
        }

        // Class match
        if let Some(ref cls) = self.class {
            if device.class.to_lowercase() != cls.to_lowercase() {
                return false;
            }
        }

        // Bus match
        if let Some(ref b) = self.bus {
            if device.bus.to_lowercase() != b.to_lowercase() {
                return false;
            }
        }

        true
    }
}

impl Default for DeviceMatcher {
    fn default() -> Self {
        Self::new()
    }
}
