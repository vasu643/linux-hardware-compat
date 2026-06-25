use crate::signatures::*;

pub struct HardwareNormalizer;

impl HardwareNormalizer {
    /// Normalize detected hardware into canonical form
    pub fn normalize(sig: HardwareSignature) -> NormalizedHardware {
        NormalizedHardware {
            signature: sig,
            classification: Self::classify_hardware(&sig),
            support_level: Self::estimate_support_level(&sig),
            required_packages: Self::determine_packages(&sig),
            quirks: Self::identify_quirks(&sig),
        }
    }

    fn classify_hardware(sig: &HardwareSignature) -> HardwareClass {
        if sig.gpu_topology.is_some() {
            HardwareClass::Gaming
        } else if sig.dmi_identity.as_ref().map_or(false, |d| d.product_name.contains("ThinkPad")) {
            HardwareClass::BusinessLaptop
        } else if sig.dmi_identity.as_ref().map_or(false, |d| d.chassis_type.as_deref() == Some("9")) {
            HardwareClass::Laptop
        } else {
            HardwareClass::Desktop
        }
    }

    fn estimate_support_level(sig: &HardwareSignature) -> SupportLevel {
        let mut score = 0;

        if sig.pci_usb_id.is_some() {
            score += 25;
        }
        if sig.dmi_identity.is_some() {
            score += 25;
        }
        if sig.acpi_identity.is_some() {
            score += 20;
        }
        if sig.audio_topology.is_some() {
            score += 15;
        }
        if sig.gpu_topology.is_some() {
            score += 15;
        }

        match score {
            85..=100 => SupportLevel::Full,
            60..=84 => SupportLevel::Partial,
            _ => SupportLevel::BestEffort,
        }
    }

    fn determine_packages(sig: &HardwareSignature) -> Vec<String> {
        let mut packages = vec!["linux-firmware".to_string()];

        if let Some(gpu) = &sig.gpu_topology {
            match gpu {
                GPUTopology::IntelOnly { .. } => {
                    packages.push("intel-media-driver".to_string());
                }
                GPUTopology::AMDOnly { .. } => {
                    packages.push("amdgpu-dkms".to_string());
                }
                GPUTopology::NVIDIAOnly { .. } => {
                    packages.push("nvidia-driver-latest-dkms".to_string());
                }
                GPUTopology::IntelNVIDIAHybrid { .. } => {
                    packages.push("intel-media-driver".to_string());
                    packages.push("nvidia-driver-latest-dkms".to_string());
                }
                GPUTopology::AMDNVIDIAHybrid { .. } => {
                    packages.push("amdgpu-dkms".to_string());
                    packages.push("nvidia-driver-latest-dkms".to_string());
                }
                _ => {}
            }
        }

        if sig.audio_topology.is_some() {
            packages.push("alsa-ucm-conf".to_string());
            packages.push("sof-firmware".to_string());
        }

        packages
    }

    fn identify_quirks(sig: &HardwareSignature) -> Vec<String> {
        let mut quirks = Vec::new();

        if let Some(dmi) = &sig.dmi_identity {
            if dmi.system_vendor.contains("LENOVO") {
                quirks.push("thinkpad-battery-threshold".to_string());
                quirks.push("thinkpad-fn-keys".to_string());
            } else if dmi.system_vendor.contains("Dell") {
                quirks.push("dell-power-management".to_string());
            } else if dmi.system_vendor.contains("ASUS") {
                quirks.push("asus-battery-management".to_string());
            }
        }

        quirks
    }
}

#[derive(Debug, Clone)]
pub struct NormalizedHardware {
    pub signature: HardwareSignature,
    pub classification: HardwareClass,
    pub support_level: SupportLevel,
    pub required_packages: Vec<String>,
    pub quirks: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum HardwareClass {
    Laptop,
    BusinessLaptop,
    Desktop,
    Workstation,
    Gaming,
    Server,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SupportLevel {
    Full,       // All hardware fully supported
    Partial,    // Most hardware supported, some quirks needed
    BestEffort, // Unknown or partially supported
}
