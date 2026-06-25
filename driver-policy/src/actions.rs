use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PolicyAction {
    #[serde(rename = "install_package")]
    InstallPackage { packages: Vec<String> },
    
    #[serde(rename = "blacklist_module")]
    BlacklistModule { modules: Vec<String> },
    
    #[serde(rename = "load_module")]
    LoadModule { modules: Vec<String> },
    
    #[serde(rename = "add_kernel_arg")]
    AddKernelArg { args: Vec<String> },
    
    #[serde(rename = "secure_boot_mok_enroll")]
    SecureBootMOKEnroll { },
    
    #[serde(rename = "write_udev_rule")]
    WriteUdevRule { rule: String, path: String },
    
    #[serde(rename = "ucm_audio_profile")]
    UCMAudioProfile { profile: String },
    
    #[serde(rename = "run_script")]
    RunScript { script: String, args: Vec<String> },
}

impl PolicyAction {
    pub fn description(&self) -> String {
        match self {
            PolicyAction::InstallPackage { packages } => {
                format!("Install packages: {}", packages.join(", "))
            }
            PolicyAction::BlacklistModule { modules } => {
                format!("Blacklist modules: {}", modules.join(", "))
            }
            PolicyAction::LoadModule { modules } => {
                format!("Load modules: {}", modules.join(", "))
            }
            PolicyAction::AddKernelArg { args } => {
                format!("Add kernel arguments: {}", args.join(" "))
            }
            PolicyAction::SecureBootMOKEnroll { } => {
                "Enroll MOK for Secure Boot".to_string()
            }
            PolicyAction::WriteUdevRule { rule, path } => {
                format!("Write udev rule to {}", path)
            }
            PolicyAction::UCMAudioProfile { profile } => {
                format!("Apply ALSA UCM profile: {}", profile)
            }
            PolicyAction::RunScript { script, args } => {
                format!("Run script: {} {}", script, args.join(" "))
            }
        }
    }
}
