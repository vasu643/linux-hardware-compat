use crate::quirks::{OEMQuirk, QuirkAction};
use log::{info, warn, error};
use std::fs;
use std::path::Path;
use std::process::Command;
use std::collections::HashMap;

pub struct QuirksDaemon {
    quirks: Vec<OEMQuirk>,
    system_info: SystemInfo,
}

#[derive(Debug, Clone)]
pub struct SystemInfo {
    pub system_manufacturer: String,
    pub system_product_name: String,
    pub board_manufacturer: String,
    pub bios_vendor: String,
}

impl SystemInfo {
    pub fn load_from_dmi() -> Result<Self, Box<dyn std::error::Error>> {
        let dmi_base = "/sys/class/dmi/id";
        
        let system_manufacturer = fs::read_to_string(format!("{}/sys_vendor", dmi_base))
            .unwrap_or_default()
            .trim()
            .to_string();
        
        let system_product_name = fs::read_to_string(format!("{}/product_name", dmi_base))
            .unwrap_or_default()
            .trim()
            .to_string();
        
        let board_manufacturer = fs::read_to_string(format!("{}/board_vendor", dmi_base))
            .unwrap_or_default()
            .trim()
            .to_string();
        
        let bios_vendor = fs::read_to_string(format!("{}/bios_vendor", dmi_base))
            .unwrap_or_default()
            .trim()
            .to_string();
        
        Ok(SystemInfo {
            system_manufacturer,
            system_product_name,
            board_manufacturer,
            bios_vendor,
        })
    }
}

impl QuirksDaemon {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        info!("Initializing OEM Quirks Daemon...");
        
        let system_info = SystemInfo::load_from_dmi()?;
        info!("System: {} {}", system_info.system_manufacturer, system_info.system_product_name);
        
        Ok(QuirksDaemon {
            quirks: Vec::new(),
            system_info,
        })
    }

    /// Load quirks from YAML configuration
    pub fn load_quirks(&mut self, quirks_file: &str) -> Result<(), Box<dyn std::error::Error>> {
        info!("[*] Loading OEM quirks from: {}", quirks_file);
        
        let yaml_content = fs::read_to_string(quirks_file)?;
        let quirks: Vec<OEMQuirk> = serde_yaml::from_str(&yaml_content)?;
        
        self.quirks = quirks;
        info!("[✓] Loaded {} OEM quirks", self.quirks.len());
        Ok(())
    }

    /// Find matching quirks for this system
    pub fn find_matching_quirks(&self) -> Vec<&OEMQuirk> {
        let mut matches = Vec::new();
        
        for quirk in &self.quirks {
            if !quirk.enabled {
                continue;
            }
            
            if quirk.system_manufacturer.to_lowercase() != self.system_info.system_manufacturer.to_lowercase() {
                continue;
            }
            
            if let Some(ref product) = quirk.system_product_name {
                if !self.system_info.system_product_name.to_lowercase().contains(&product.to_lowercase()) {
                    continue;
                }
            }
            
            info!("✓ Matched quirk: {}", quirk.name);
            matches.push(quirk);
        }
        
        matches
    }

    /// Apply matched quirks
    pub async fn apply_quirks(&self, quirks: Vec<&OEMQuirk>) -> Result<(), Box<dyn std::error::Error>> {
        for quirk in quirks {
            info!("\n[*] Applying OEM quirk: {}", quirk.name);
            info!("    Description: {}", quirk.description);
            
            for action in &quirk.actions {
                info!("  → {}", action.description());
                self.execute_quirk_action(action).await?;
            }
        }
        Ok(())
    }

    /// Execute a single quirk action
    async fn execute_quirk_action(&self, action: &QuirkAction) -> Result<(), Box<dyn std::error::Error>> {
        match action {
            QuirkAction::SetBatteryThreshold { start_percentage, stop_percentage } => {
                self.set_battery_threshold(*start_percentage, *stop_percentage).await?
            }
            QuirkAction::ApplyAudioProfile { profile_name } => {
                self.apply_audio_profile(profile_name).await?
            }
            QuirkAction::EnableFnKeys { module } => {
                self.enable_fn_keys(module).await?
            }
            QuirkAction::FixTouchpad { driver } => {
                self.fix_touchpad(driver).await?
            }
            QuirkAction::ThermalManagement { governor, scaling_min_freq, scaling_max_freq } => {
                self.configure_thermal_management(governor, scaling_min_freq.as_deref(), scaling_max_freq.as_deref()).await?
            }
            QuirkAction::DisablePCIeASPM => {
                self.disable_pcie_aspm().await?
            }
            QuirkAction::ApplyACPIQuirk { params } => {
                self.apply_acpi_quirk(params).await?
            }
        }
        Ok(())
    }

    /// Set battery charge thresholds (ThinkPad, ASUS, etc.)
    async fn set_battery_threshold(&self, start: u32, stop: u32) -> Result<(), Box<dyn std::error::Error>> {
        info!("[*] Setting battery threshold: {}% - {}%", start, stop);
        
        // ThinkPad battery management
        let tp_start = "/sys/class/power_supply/BAT0/charge_start_threshold";
        let tp_stop = "/sys/class/power_supply/BAT0/charge_stop_threshold";
        
        if Path::new(tp_start).exists() && Path::new(tp_stop).exists() {
            Command::new("sudo")
                .arg("bash")
                .arg("-c")
                .arg(format!("echo {} > {}", start, tp_start))
                .status()?;
            
            Command::new("sudo")
                .arg("bash")
                .arg("-c")
                .arg(format!("echo {} > {}", stop, tp_stop))
                .status()?;
            
            info!("[✓] ThinkPad battery threshold set");
            return Ok(());
        }
        
        // ASUS battery management
        let asus_thresh = "/sys/class/power_supply/BAT0/asus_charge_limit";
        if Path::new(asus_thresh).exists() {
            Command::new("sudo")
                .arg("bash")
                .arg("-c")
                .arg(format!("echo {} > {}", stop, asus_thresh))
                .status()?;
            
            info!("[✓] ASUS battery threshold set");
            return Ok(());
        }
        
        warn!("Battery threshold not supported on this system");
        Ok(())
    }

    /// Apply audio routing profile
    async fn apply_audio_profile(&self, profile: &str) -> Result<(), Box<dyn std::error::Error>> {
        info!("[*] Applying audio profile: {}", profile);
        
        // ALSA UCM profile application
        let ucm_path = format!("/usr/share/alsa/ucm2/{}", profile);
        if Path::new(&ucm_path).exists() {
            info!("[✓] Audio profile found: {}", ucm_path);
            // Profile application is handled by PulseAudio/PipeWire
        } else {
            warn!("Audio profile not found: {}", ucm_path);
        }
        
        Ok(())
    }

    /// Enable special Fn keys
    async fn enable_fn_keys(&self, module: &str) -> Result<(), Box<dyn std::error::Error>> {
        info!("[*] Enabling Fn keys with module: {}", module);
        
        Command::new("sudo")
            .arg("modprobe")
            .arg(module)
            .status()?;
        
        info!("[✓] Fn keys module loaded");
        Ok(())
    }

    /// Fix touchpad issues
    async fn fix_touchpad(&self, driver: &str) -> Result<(), Box<dyn std::error::Error>> {
        info!("[*] Configuring touchpad with driver: {}", driver);
        
        let xorg_conf = format!("/etc/X11/xorg.conf.d/99-touchpad.conf", );
        let content = match driver {
            "synaptics" => {
                r#"Section "InputClass"
    Identifier "touchpad"
    MatchProduct "Synaptics"
    Driver "synaptics"
    Option "TapButton1" "1"
    Option "TapButton2" "3"
    Option "TapButton3" "2"
EndSection"#
            }
            "libinput" => {
                r#"Section "InputClass"
    Identifier "touchpad"
    MatchDriver "libinput"
    Option "Tapping" "on"
    Option "NaturalScrolling" "true"
EndSection"#
            }
            _ => {
                warn!("Unknown touchpad driver: {}", driver);
                return Ok(());
            }
        };
        
        fs::create_dir_all("/etc/X11/xorg.conf.d")?;
        fs::write(&xorg_conf, content)?;
        
        info!("[✓] Touchpad configuration applied");
        Ok(())
    }

    /// Configure CPU frequency scaling and thermal management
    async fn configure_thermal_management(
        &self,
        governor: &str,
        scaling_min_freq: Option<&str>,
        scaling_max_freq: Option<&str>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        info!("[*] Configuring thermal management: governor={}", governor);
        
        let cpufreq_path = "/sys/devices/system/cpu/cpu0/cpufreq";
        
        if Path::new(cpufreq_path).exists() {
            // Set governor
            let scaling_gov = format!("{}/scaling_governor", cpufreq_path);
            Command::new("sudo")
                .arg("bash")
                .arg("-c")
                .arg(format!("echo {} > {}", governor, scaling_gov))
                .status()?;
            
            // Set frequency scaling limits if provided
            if let Some(min_freq) = scaling_min_freq {
                let scaling_min = format!("{}/scaling_min_freq", cpufreq_path);
                Command::new("sudo")
                    .arg("bash")
                    .arg("-c")
                    .arg(format!("echo {} > {}", min_freq, scaling_min))
                    .status()?;
            }
            
            if let Some(max_freq) = scaling_max_freq {
                let scaling_max = format!("{}/scaling_max_freq", cpufreq_path);
                Command::new("sudo")
                    .arg("bash")
                    .arg("-c")
                    .arg(format!("echo {} > {}", max_freq, scaling_max))
                    .status()?;
            }
            
            info!("[✓] Thermal management configured");
        } else {
            warn!("CPU frequency scaling not available");
        }
        
        Ok(())
    }

    /// Disable PCIe Active State Power Management (ASPM)
    async fn disable_pcie_aspm(&self) -> Result<(), Box<dyn std::error::Error>> {
        info!("[*] Disabling PCIe ASPM");
        
        let aspm_path = "/sys/module/pcie_aspm/parameters/policy";
        if Path::new(aspm_path).exists() {
            Command::new("sudo")
                .arg("bash")
                .arg("-c")
                .arg(format!("echo performance > {}", aspm_path))
                .status()?;
            
            info!("[✓] PCIe ASPM disabled");
        } else {
            warn!("PCIe ASPM control not available");
        }
        
        Ok(())
    }

    /// Apply generic ACPI quirks
    async fn apply_acpi_quirk(&self, params: &HashMap<String, String>) -> Result<(), Box<dyn std::error::Error>> {
        info!("[*] Applying ACPI quirks ({} parameters)", params.len());
        
        for (key, value) in params {
            let acpi_path = format!("/sys/module/acpi/parameters/{}", key);
            if Path::new(&acpi_path).exists() {
                Command::new("sudo")
                    .arg("bash")
                    .arg("-c")
                    .arg(format!("echo {} > {}", value, acpi_path))
                    .status()?;
                
                info!("[✓] Set {} = {}", key, value);
            }
        }
        
        Ok(())
    }
}
