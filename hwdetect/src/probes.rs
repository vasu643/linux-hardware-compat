use crate::signatures::*;
use log::{info, warn};
use std::fs;
use std::path::Path;
use std::process::Command;

pub struct HardwareProbe;

impl HardwareProbe {
    /// Level A: Probe PCI/USB exact identifiers
    pub fn probe_pci_usb_devices() -> Result<Vec<PCIUSBIdentifier>, Box<dyn std::error::Error>> {
        info!("[*] Probing PCI/USB devices with exact identification...");
        let mut devices = Vec::new();

        // PCI devices
        let pci_path = "/sys/bus/pci/devices";
        if Path::new(pci_path).exists() {
            for entry in fs::read_dir(pci_path)? {
                let entry = entry?;
                let path = entry.path();

                if let Ok(device) = Self::parse_pci_device(&path) {
                    devices.push(device);
                }
            }
        }

        // USB devices
        let usb_path = "/sys/bus/usb/devices";
        if Path::new(usb_path).exists() {
            for entry in fs::read_dir(usb_path)? {
                let entry = entry?;
                let path = entry.path();
                let file_name = entry.file_name();

                if let Some(name_str) = file_name.to_str() {
                    if name_str.contains('-') && !name_str.starts_with('.') {
                        if let Ok(device) = Self::parse_usb_device(&path) {
                            devices.push(device);
                        }
                    }
                }
            }
        }

        info!("[✓] Found {} PCI/USB devices", devices.len());
        Ok(devices)
    }

    fn parse_pci_device(path: &Path) -> Result<PCIUSBIdentifier, Box<dyn std::error::Error>> {
        let vendor_id = fs::read_to_string(path.join("vendor"))?
            .trim_start_matches("0x")
            .trim()
            .to_lowercase();
        let device_id = fs::read_to_string(path.join("device"))?
            .trim_start_matches("0x")
            .trim()
            .to_lowercase();
        let class = fs::read_to_string(path.join("class"))?
            .trim_start_matches("0x")
            .trim()
            .to_lowercase();

        let subvendor_id = fs::read_to_string(path.join("subsystem_vendor"))
            .ok()
            .map(|s| s.trim_start_matches("0x").trim().to_lowercase());
        let subdevice_id = fs::read_to_string(path.join("subsystem_device"))
            .ok()
            .map(|s| s.trim_start_matches("0x").trim().to_lowercase());

        let description = HARDWARE_DB.describe_pci(&vendor_id, &device_id);

        Ok(PCIUSBIdentifier {
            vendor_id,
            device_id,
            subvendor_id,
            subdevice_id,
            class,
            subclass: None,
            prog_if: None,
            bus_type: "pci".to_string(),
            description,
        })
    }

    fn parse_usb_device(path: &Path) -> Result<PCIUSBIdentifier, Box<dyn std::error::Error>> {
        let vendor_id = fs::read_to_string(path.join("idVendor"))?
            .trim()
            .to_lowercase();
        let device_id = fs::read_to_string(path.join("idProduct"))?
            .trim()
            .to_lowercase();
        let manufacturer = fs::read_to_string(path.join("manufacturer"))
            .unwrap_or_else(|_| "Unknown".to_string());
        let product = fs::read_to_string(path.join("product"))
            .unwrap_or_else(|_| "Unknown Product".to_string());

        Ok(PCIUSBIdentifier {
            vendor_id,
            device_id,
            subvendor_id: None,
            subdevice_id: None,
            class: "ffff00".to_string(),
            subclass: None,
            prog_if: None,
            bus_type: "usb".to_string(),
            description: format!("{} {}", manufacturer, product),
        })
    }

    /// Level B: Probe DMI/SMBIOS identity
    pub fn probe_dmi_identity() -> Result<Option<DMIIdentity>, Box<dyn std::error::Error>> {
        info!("[*] Probing DMI/SMBIOS identity...");

        let dmi_base = "/sys/class/dmi/id";
        if !Path::new(dmi_base).exists() {
            return Ok(None);
        }

        let read_dmi = |field: &str| -> String {
            fs::read_to_string(format!("{}/{}", dmi_base, field))
                .unwrap_or_default()
                .trim()
                .to_string()
        };

        let identity = DMIIdentity {
            system_vendor: read_dmi("sys_vendor"),
            product_name: read_dmi("product_name"),
            product_version: Some(read_dmi("product_version")),
            product_serial: Some(read_dmi("product_serial")),
            board_vendor: read_dmi("board_vendor"),
            board_name: read_dmi("board_name"),
            board_version: Some(read_dmi("board_version")),
            bios_vendor: read_dmi("bios_vendor"),
            bios_version: read_dmi("bios_version"),
            bios_date: read_dmi("bios_date"),
            chassis_type: Some(read_dmi("chassis_type")),
        };

        info!("[✓] DMI: {} {}", identity.system_vendor, identity.product_name);
        Ok(Some(identity))
    }

    /// Level C: Probe ACPI platform identity
    pub fn probe_acpi_identity() -> Result<Option<ACPIIdentity>, Box<dyn std::error::Error>> {
        info!("[*] Probing ACPI platform devices...");

        let mut acpi_hids = Vec::new();
        let mut platform_devices = Vec::new();
        let mut wmi_guids = Vec::new();

        // Scan ACPI devices
        if let Ok(entries) = fs::read_dir("/sys/bus/acpi/devices") {
            for entry in entries.flatten() {
                if let Ok(filename) = entry.file_name().into_string() {
                    acpi_hids.push(filename);
                }
            }
        }

        // Scan platform devices
        if let Ok(entries) = fs::read_dir("/sys/bus/platform/devices") {
            for entry in entries.flatten() {
                if let Ok(filename) = entry.file_name().into_string() {
                    platform_devices.push(filename);
                }
            }
        }

        // Scan WMI GUIDs
        if Path::new("/sys/class/wmi").exists() {
            if let Ok(entries) = fs::read_dir("/sys/class/wmi") {
                for entry in entries.flatten() {
                    if let Ok(filename) = entry.file_name().into_string() {
                        wmi_guids.push(filename);
                    }
                }
            }
        }

        let identity = ACPIIdentity {
            acpi_hids,
            platform_devices,
            wmi_guids,
            ec_events: Vec::new(),
            acpi_methods: Vec::new(),
        };

        info!("[✓] Found {} ACPI devices, {} platform devices", 
            identity.acpi_hids.len(), identity.platform_devices.len());
        Ok(Some(identity))
    }

    /// Level D: Probe audio topology
    pub fn probe_audio_topology() -> Result<Option<AudioTopology>, Box<dyn std::error::Error>> {
        info!("[*] Probing audio topology...");

        let asound_path = "/proc/asound";
        if !Path::new(asound_path).exists() {
            return Ok(None);
        }

        // Read ALSA info
        let cards_file = format!("{}/cards", asound_path);
        if let Ok(content) = fs::read_to_string(&cards_file) {
            for line in content.lines() {
                if line.starts_with(' ') {
                    let codec_name = line.trim().to_string();
                    let codec_id = extract_codec_id(&codec_name);

                    let topology = AudioTopology {
                        codec_name: codec_name.clone(),
                        codec_id,
                        dsp_firmware: detect_sof_firmware(),
                        ucm_profile: detect_ucm_profile(),
                        speaker_path: None,
                        mic_path: None,
                        jack_path: None,
                        bluetooth_support: true,
                    };

                    info!("[✓] Audio: {}", codec_name);
                    return Ok(Some(topology));
                }
            }
        }

        Ok(None)
    }

    /// Level E: Probe GPU topology
    pub fn probe_gpu_topology() -> Result<Option<GPUTopology>, Box<dyn std::error::Error>> {
        info!("[*] Probing GPU topology...");

        let pci_path = "/sys/bus/pci/devices";
        let mut intel_gpu = None;
        let mut amd_gpu = None;
        let mut nvidia_gpu = None;

        if Path::new(pci_path).exists() {
            for entry in fs::read_dir(pci_path)? {
                let entry = entry?;
                let path = entry.path();

                if let Ok(vendor_id) = fs::read_to_string(path.join("vendor")) {
                    let vendor = vendor_id.trim_start_matches("0x").trim();
                    if let Ok(class) = fs::read_to_string(path.join("class")) {
                        let cls = class.trim_start_matches("0x").trim();

                        if cls == "0300" || cls == "0380" {
                            if vendor == "8086" {
                                intel_gpu = Some("Intel iGPU".to_string());
                            } else if vendor == "1022" {
                                amd_gpu = Some("AMD iGPU".to_string());
                            } else if vendor == "10de" {
                                nvidia_gpu = Some("NVIDIA dGPU".to_string());
                            }
                        }
                    }
                }
            }
        }

        let topology = match (intel_gpu, amd_gpu, nvidia_gpu) {
            (Some(ig), None, None) => GPUTopology::IntelOnly { model: ig, vram_mb: 0 },
            (None, Some(ag), None) => GPUTopology::AMDOnly { model: ag, vram_mb: 0 },
            (None, None, Some(ng)) => GPUTopology::NVIDIAOnly {
                model: ng,
                vram_mb: 0,
                secure_boot_required: true,
            },
            (Some(ig), None, Some(ng)) => GPUTopology::IntelNVIDIAHybrid {
                igpu: ig,
                dgpu: ng,
            },
            (None, Some(ag), Some(ng)) => GPUTopology::AMDNVIDIAHybrid {
                igpu: ag,
                dgpu: ng,
            },
            _ => return Ok(None),
        };

        info!("[✓] GPU Topology: {:?}", topology);
        Ok(Some(topology))
    }
}

fn extract_codec_id(codec_name: &str) -> String {
    codec_name
        .split_whitespace()
        .last()
        .unwrap_or("unknown")
        .to_string()
}

fn detect_sof_firmware() -> Option<String> {
    if Path::new("/lib/firmware/intel").exists() {
        Some("sof-intel".to_string())
    } else {
        None
    }
}

fn detect_ucm_profile() -> Option<String> {
    if Path::new("/usr/share/alsa/ucm2").exists() {
        Some("HDA-Intel".to_string())
    } else {
        None
    }
}

// Placeholder for HARDWARE_DB - will be defined elsewhere
pub struct HARDWARE_DB;

impl HARDWARE_DB {
    pub fn describe_pci(vendor_id: &str, device_id: &str) -> String {
        match (vendor_id, device_id) {
            ("8086", "5500") => "Intel AX211 Wi-Fi".to_string(),
            ("8086", "9a49") => "Intel Iris Xe Graphics".to_string(),
            ("10de", "2484") => "NVIDIA GeForce RTX 4070".to_string(),
            ("10ec", "8852") => "Realtek RTL8852BE Wi-Fi".to_string(),
            ("1022", "164e") => "AMD 780M Radeon Graphics".to_string(),
            _ => format!("Unknown Device ({}/{})", vendor_id, device_id),
        }
    }
}
