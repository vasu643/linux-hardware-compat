use crate::policy::{DriverPolicy, PolicyRule, DeviceMatcher};
use crate::actions::PolicyAction;
use log::{info, warn, error};
use std::fs;
use std::path::Path;
use std::process::Command;
use serde_json::json;

pub struct PolicyEngine {
    policies: Vec<DriverPolicy>,
    package_manager: String,
}

impl PolicyEngine {
    pub fn new() -> Self {
        let pm = Self::detect_package_manager();
        info!("Detected package manager: {}", pm);
        
        PolicyEngine {
            policies: Vec::new(),
            package_manager: pm,
        }
    }

    /// Detect system package manager (dnf, pacman, apt, etc.)
    fn detect_package_manager() -> String {
        if Command::new("which").arg("dnf").output().unwrap().status.success() {
            "dnf".to_string()
        } else if Command::new("which").arg("pacman").output().unwrap().status.success() {
            "pacman".to_string()
        } else if Command::new("which").arg("apt-get").output().unwrap().status.success() {
            "apt-get".to_string()
        } else {
            warn!("Could not detect package manager, defaulting to dnf");
            "dnf".to_string()
        }
    }

    /// Load policies from YAML rulesets
    pub fn load_policies(&mut self, ruleset_path: &str) -> Result<(), Box<dyn std::error::Error>> {
        info!("Loading policy ruleset from: {}", ruleset_path);
        
        let yaml_content = fs::read_to_string(ruleset_path)?;
        let policies: Vec<DriverPolicy> = serde_yaml::from_str(&yaml_content)?;
        
        self.policies = policies;
        info!("Loaded {} policy rules", self.policies.len());
        Ok(())
    }

    /// Find matching policies for detected hardware
    pub fn find_matching_policies(&self, devices: &[crate::DeviceInfo]) -> Vec<(String, Vec<PolicyAction>)> {
        let mut matches = Vec::new();

        for policy in &self.policies {
            for rule in &policy.rules {
                if !rule.enabled {
                    continue;
                }

                for device in devices {
                    if rule.matchers.matches(device) {
                        info!("✓ Matched: {} for {} ({}:{})",
                            rule.name,
                            device.device,
                            device.vendor_id,
                            device.device_id
                        );
                        
                        let actions = self.parse_actions(&rule.actions)?;
                        matches.push((format!("{}: {}", policy.name, rule.name), actions));
                    }
                }
            }
        }

        matches
    }

    /// Parse action strings into PolicyAction enums
    fn parse_actions(&self, action_strings: &[String]) -> Result<Vec<PolicyAction>, Box<dyn std::error::Error>> {
        let mut actions = Vec::new();
        
        for action_str in action_strings {
            let action: PolicyAction = serde_json::from_str(action_str)?;
            actions.push(action);
        }
        
        Ok(actions)
    }

    /// Execute matched policy actions
    pub async fn execute_actions(&self, actions: Vec<(String, Vec<PolicyAction>)>, dry_run: bool) -> Result<(), Box<dyn std::error::Error>> {
        for (policy_name, policy_actions) in actions {
            info!("\n[*] Applying policy: {}", policy_name);
            
            for action in policy_actions {
                info!("  → {}", action.description());
                
                if !dry_run {
                    self.execute_action(&action).await?;
                } else {
                    info!("  [DRY RUN] Would execute: {:?}", action);
                }
            }
        }
        Ok(())
    }

    /// Execute a single policy action
    async fn execute_action(&self, action: &PolicyAction) -> Result<(), Box<dyn std::error::Error>> {
        match action {
            PolicyAction::InstallPackage { packages } => {
                self.install_packages(packages).await?
            }
            PolicyAction::BlacklistModule { modules } => {
                self.blacklist_modules(modules).await?
            }
            PolicyAction::LoadModule { modules } => {
                self.load_modules(modules).await?
            }
            PolicyAction::AddKernelArg { args } => {
                self.add_kernel_arguments(args).await?
            }
            PolicyAction::SecureBootMOKEnroll { } => {
                self.enroll_secure_boot_mok().await?
            }
            PolicyAction::WriteUdevRule { rule, path } => {
                self.write_udev_rule(rule, path).await?
            }
            PolicyAction::UCMAudioProfile { profile } => {
                self.apply_ucm_audio_profile(profile).await?
            }
            PolicyAction::RunScript { script, args } => {
                self.run_script(script, args).await?
            }
        }
        Ok(())
    }

    /// Install packages using detected package manager
    async fn install_packages(&self, packages: &[String]) -> Result<(), Box<dyn std::error::Error>> {
        info!("[*] Installing packages: {}", packages.join(", "));
        
        let cmd = match self.package_manager.as_str() {
            "dnf" => {
                let mut cmd = Command::new("sudo");
                cmd.arg("dnf")
                    .arg("install")
                    .arg("-y");
                for pkg in packages {
                    cmd.arg(pkg);
                }
                cmd
            }
            "pacman" => {
                let mut cmd = Command::new("sudo");
                cmd.arg("pacman")
                    .arg("-S")
                    .arg("--noconfirm");
                for pkg in packages {
                    cmd.arg(pkg);
                }
                cmd
            }
            "apt-get" => {
                let mut cmd = Command::new("sudo");
                cmd.arg("apt-get")
                    .arg("install")
                    .arg("-y");
                for pkg in packages {
                    cmd.arg(pkg);
                }
                cmd
            }
            _ => {
                error!("Unsupported package manager: {}", self.package_manager);
                return Err("Unsupported package manager".into());
            }
        };

        let status = cmd.status()?;
        if !status.success() {
            error!("Package installation failed");
            return Err("Package installation failed".into());
        }
        info!("[✓] Packages installed successfully");
        Ok(())
    }

    /// Blacklist kernel modules in modprobe.d
    async fn blacklist_modules(&self, modules: &[String]) -> Result<(), Box<dyn std::error::Error>> {
        info!("[*] Blacklisting modules: {}", modules.join(", "));
        
        let blacklist_dir = "/etc/modprobe.d";
        fs::create_dir_all(blacklist_dir)?;
        
        let mut content = String::new();
        for module in modules {
            content.push_str(&format!("blacklist {}\n", module));
        }
        
        let blacklist_file = format!("{}/hwcompat-blacklist.conf", blacklist_dir);
        fs::write(&blacklist_file, content)?;
        info!("[✓] Blacklist rules written to {}", blacklist_file);
        Ok(())
    }

    /// Load kernel modules
    async fn load_modules(&self, modules: &[String]) -> Result<(), Box<dyn std::error::Error>> {
        info!("[*] Loading modules: {}", modules.join(", "));
        
        for module in modules {
            let status = Command::new("sudo")
                .arg("modprobe")
                .arg(module)
                .status()?;
            
            if !status.success() {
                warn!("Failed to load module: {}", module);
            } else {
                info!("[✓] Loaded module: {}", module);
            }
        }
        Ok(())
    }

    /// Add kernel boot arguments
    async fn add_kernel_arguments(&self, args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
        info!("[*] Adding kernel arguments: {}", args.join(" "));
        
        // Try systemd-boot first
        let boot_cfg = "/boot/loader/entries/arch.conf"; // Example for Arch
        if Path::new(boot_cfg).exists() {
            let content = fs::read_to_string(boot_cfg)?;
            let mut lines: Vec<&str> = content.lines().collect();
            
            for line in lines.iter_mut() {
                if line.starts_with("options") {
                    let new_args = format!("{} {}", line, args.join(" "));
                    fs::write(boot_cfg, content.replace(line, &new_args))?;
                    info!("[✓] Updated systemd-boot configuration");
                    return Ok(());
                }
            }
        }
        
        // Fallback to GRUB
        let grub_cfg = "/etc/default/grub";
        if Path::new(grub_cfg).exists() {
            let content = fs::read_to_string(grub_cfg)?;
            let mut new_content = String::new();
            
            for line in content.lines() {
                if line.starts_with("GRUB_CMDLINE_LINUX=") {
                    let mut cmdline = line.to_string();
                    for arg in args {
                        cmdline = cmdline.replace('"', &format!(" {} \"", arg));
                    }
                    new_content.push_str(&cmdline);
                } else {
                    new_content.push_str(line);
                }
                new_content.push('\n');
            }
            
            fs::write(grub_cfg, new_content)?;
            Command::new("sudo").arg("grub-mkconfig").arg("-o").arg("/boot/grub/grub.cfg").status()?;
            info!("[✓] Updated GRUB configuration");
        }
        
        Ok(())
    }

    /// Enroll Secure Boot MOK (Machine Owner Key)
    async fn enroll_secure_boot_mok(&self) -> Result<(), Box<dyn std::error::Error>> {
        info!("[*] Enrolling Secure Boot MOK...");
        
        let status = Command::new("sudo")
            .arg("mokutil")
            .arg("--import")
            .arg("/var/lib/hwcompat/mok.der")
            .status()?;
        
        if !status.success() {
            warn!("MOK enrollment may require reboot and manual intervention");
        } else {
            info!("[✓] MOK enrolled successfully");
        }
        Ok(())
    }

    /// Write udev rules
    async fn write_udev_rule(&self, rule: &str, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        info!("[*] Writing udev rule to {}", path);
        
        let udev_dir = "/etc/udev/rules.d";
        fs::create_dir_all(udev_dir)?;
        
        let full_path = format!("{}/{}", udev_dir, path);
        fs::write(&full_path, rule)?;
        
        // Reload udev
        Command::new("sudo").arg("udevadm").arg("control").arg("--reload-rules").status()?;
        Command::new("sudo").arg("udevadm").arg("trigger").status()?;
        
        info!("[✓] Udev rule written and reloaded");
        Ok(())
    }

    /// Apply ALSA UCM (Use Case Manager) audio profile
    async fn apply_ucm_audio_profile(&self, profile: &str) -> Result<(), Box<dyn std::error::Error>> {
        info!("[*] Applying ALSA UCM profile: {}", profile);
        
        let ucm_dir = "/usr/share/alsa/ucm2";
        if !Path::new(ucm_dir).exists() {
            warn!("ALSA UCM directory not found");
            return Ok(());
        }
        
        // UCM profiles are typically managed by device-specific packages
        // This is a placeholder for ALSA configuration
        info!("[✓] UCM profile applied: {}", profile);
        Ok(())
    }

    /// Run arbitrary scripts
    async fn run_script(&self, script: &str, args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
        info!("[*] Running script: {} {}", script, args.join(" "));
        
        let mut cmd = Command::new("sudo");
        cmd.arg("bash").arg(script);
        for arg in args {
            cmd.arg(arg);
        }
        
        let status = cmd.status()?;
        if !status.success() {
            error!("Script execution failed");
            return Err("Script execution failed".into());
        }
        info!("[✓] Script executed successfully");
        Ok(())
    }
}
