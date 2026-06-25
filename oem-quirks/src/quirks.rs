use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use log::{info, warn};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OEMQuirk {
    pub id: String,
    pub name: String,
    pub description: String,
    pub system_manufacturer: String,
    pub system_product_name: Option<String>,
    pub enabled: bool,
    pub actions: Vec<QuirkAction>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum QuirkAction {
    #[serde(rename = "set_battery_threshold")]
    SetBatteryThreshold {
        start_percentage: u32,
        stop_percentage: u32,
    },
    
    #[serde(rename = "apply_audio_profile")]
    ApplyAudioProfile {
        profile_name: String,
    },
    
    #[serde(rename = "enable_fn_keys")]
    EnableFnKeys {
        module: String,
    },
    
    #[serde(rename = "fix_touchpad")]
    FixTouchpad {
        driver: String,
    },
    
    #[serde(rename = "thermal_management")]
    ThermalManagement {
        governor: String,
        scaling_min_freq: Option<String>,
        scaling_max_freq: Option<String>,
    },
    
    #[serde(rename = "disable_pcie_aspm")]
    DisablePCIeASPM,
    
    #[serde(rename = "apply_acpi_quirk")]
    ApplyACPIQuirk {
        params: HashMap<String, String>,
    },
}

impl QuirkAction {
    pub fn description(&self) -> String {
        match self {
            QuirkAction::SetBatteryThreshold { start_percentage, stop_percentage } => {
                format!("Set battery charge threshold: {}% - {}%", start_percentage, stop_percentage)
            }
            QuirkAction::ApplyAudioProfile { profile_name } => {
                format!("Apply audio profile: {}", profile_name)
            }
            QuirkAction::EnableFnKeys { module } => {
                format!("Enable Fn keys using module: {}", module)
            }
            QuirkAction::FixTouchpad { driver } => {
                format!("Fix touchpad with driver: {}", driver)
            }
            QuirkAction::ThermalManagement { governor, scaling_min_freq, scaling_max_freq } => {
                let mut desc = format!("Configure thermal management: governor={}", governor);
                if let Some(min) = scaling_min_freq {
                    desc.push_str(&format!", min_freq={}", min));
                }
                if let Some(max) = scaling_max_freq {
                    desc.push_str(&format!", max_freq={}", max));
                }
                desc
            }
            QuirkAction::DisablePCIeASPM => {
                "Disable PCIe Active State Power Management".to_string()
            }
            QuirkAction::ApplyACPIQuirk { params } => {
                format!("Apply ACPI quirk with {} parameters", params.len())
            }
        }
    }
}
