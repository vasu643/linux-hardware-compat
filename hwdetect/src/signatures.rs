use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 5-level hardware identification system
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct HardwareSignature {
    /// Level A: PCI/USB exact identification
    pub pci_usb_id: Option<PCIUSBIdentifier>,
    
    /// Level B: DMI/SMBIOS model identity
    pub dmi_identity: Option<DMIIdentity>,
    
    /// Level C: ACPI platform identity
    pub acpi_identity: Option<ACPIIdentity>,
    
    /// Level D: Audio topology
    pub audio_topology: Option<AudioTopology>,
    
    /// Level E: GPU topology
    pub gpu_topology: Option<GPUTopology>,
}

/// Level A: PCI/USB Exact Identification
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PCIUSBIdentifier {
    pub vendor_id: String,      // e.g., "8086" (Intel)
    pub device_id: String,      // e.g., "5500" (specific device)
    pub subvendor_id: Option<String>,
    pub subdevice_id: Option<String>,
    pub class: String,          // e.g., "0300" (VGA Display)
    pub subclass: Option<String>,
    pub prog_if: Option<String>,
    pub bus_type: String,       // "pci" or "usb"
    pub description: String,    // Human readable: "Intel AX211 Wi-Fi"
}

/// Level B: DMI/SMBIOS Model Identity
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct DMIIdentity {
    pub system_vendor: String,
    pub product_name: String,
    pub product_version: Option<String>,
    pub product_serial: Option<String>,
    pub board_vendor: String,
    pub board_name: String,
    pub board_version: Option<String>,
    pub bios_vendor: String,
    pub bios_version: String,
    pub bios_date: String,
    pub chassis_type: Option<String>,
}

/// Level C: ACPI Platform Identity
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ACPIIdentity {
    pub acpi_hids: Vec<String>,  // ACPI HID/CID devices
    pub platform_devices: Vec<String>,  // /sys/bus/platform
    pub wmi_guids: Vec<String>,  // WMI/EC interfaces
    pub ec_events: Vec<String>,  // Embedded Controller events
    pub acpi_methods: Vec<String>,  // Available ACPI methods
}

/// Level D: Audio Topology + Codec Detection
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AudioTopology {
    pub codec_name: String,
    pub codec_id: String,
    pub dsp_firmware: Option<String>,  // e.g., "sof-*"
    pub ucm_profile: Option<String>,   // e.g., "HDA-Intel"
    pub speaker_path: Option<String>,
    pub mic_path: Option<String>,
    pub jack_path: Option<String>,
    pub bluetooth_support: bool,
}

/// Level E: GPU Topology Detection
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum GPUTopology {
    IntelOnly { model: String, vram_mb: u32 },
    AMDOnly { model: String, vram_mb: u32 },
    NVIDIAOnly { model: String, vram_mb: u32, secure_boot_required: bool },
    IntelNVIDIAHybrid { igpu: String, dgpu: String },
    AMDNVIDIAHybrid { igpu: String, dgpu: String },
    ExternalGPU { device_type: String },
}

impl HardwareSignature {
    pub fn new() -> Self {
        HardwareSignature {
            pci_usb_id: None,
            dmi_identity: None,
            acpi_identity: None,
            audio_topology: None,
            gpu_topology: None,
        }
    }

    /// Generate a unique hardware fingerprint
    pub fn fingerprint(&self) -> String {
        let mut parts = Vec::new();

        if let Some(pci) = &self.pci_usb_id {
            parts.push(format!("{}_{}", pci.vendor_id, pci.device_id));
        }

        if let Some(dmi) = &self.dmi_identity {
            parts.push(format!("{}_{}", dmi.system_vendor, dmi.product_name));
        }

        if let Some(audio) = &self.audio_topology {
            parts.push(format!("audio_{}", audio.codec_id));
        }

        parts.join("_")
    }
}

impl Default for HardwareSignature {
    fn default() -> Self {
        Self::new()
    }
}
