use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Hardware support database entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareDBEntry {
    pub id: String,
    pub name: String,
    pub pci_ids: Option<Vec<String>>,
    pub usb_ids: Option<Vec<String>>,
    pub dmi_models: Option<Vec<String>>,
    pub required_packages: Vec<String>,
    pub optional_packages: Vec<String>,
    pub kernel_args: Vec<String>,
    pub blacklist_modules: Vec<String>,
    pub quirks: Vec<String>,
    pub known_issues: Vec<String>,
    pub min_kernel_version: Option<String>,
    pub distro_specific: Option<HashMap<String, Vec<String>>>,
}

/// GPU policy rules
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GPUPolicyRule {
    pub id: String,
    pub name: String,
    pub gpu_type: GPUType,
    pub priority: i32,
    pub enabled: bool,
    pub conditions: GPUConditions,
    pub actions: GPUActions,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GPUType {
    Intel,
    AMD,
    NVIDIA,
    IntelNVIDIA,
    AMDNVIDIA,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GPUConditions {
    pub requires_secure_boot: Option<bool>,
    pub min_vram: Option<u32>,
    pub supported_displays: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GPUActions {
    pub packages: Vec<String>,
    pub kernel_modules: Vec<String>,
    pub kernel_args: Vec<String>,
    pub xorg_config: Option<String>,
    pub wayland_enabled: bool,
}

/// OEM profile for specific laptop models
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OEMProfile {
    pub id: String,
    pub vendor: String,
    pub model: String,
    pub generation: Option<String>,
    pub priority: i32,
    pub features: OEMFeatures,
    pub packages: Vec<String>,
    pub quirks: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OEMFeatures {
    pub battery_threshold_support: bool,
    pub fn_key_support: bool,
    pub thermal_management: bool,
    pub dock_support: bool,
    pub touchpad_support: bool,
    pub fingerprint_support: bool,
    pub audio_quirks_available: bool,
}

/// Audio codec quirk rules
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioCodecRule {
    pub id: String,
    pub codec_name: String,
    pub codec_id: String,
    pub ucm_profile: String,
    pub dsp_firmware: Option<String>,
    pub mic_array_support: bool,
    pub speaker_amp_quirk: Option<String>,
    pub headset_jack_quirk: Option<String>,
}

/// Network device firmware rules
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkFirmwareRule {
    pub id: String,
    pub vendor: String,
    pub device: String,
    pub firmware_package: String,
    pub driver_module: String,
    pub known_issues: Vec<String>,
    pub workarounds: Vec<String>,
}

/// Known-bad firmware blacklist
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlacklistedFirmware {
    pub id: String,
    pub firmware_name: String,
    pub affected_devices: Vec<String>,
    pub issue_description: String,
    pub safe_version: Option<String>,
}
