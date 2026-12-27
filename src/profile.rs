//! Zorin kernel meta-component profile.
//!
//! Models the Zorin-side kernel bring-up: apt package selection
//! (`linux-image-generic`, `linux-headers-generic`,
//! `initramfs-tools`, `grub-pc`/`grub-efi`, `linux-firmware`),
//! `/etc/initramfs-tools/modules`, kernel command-line
//! construction (`ro` default + Zorin `quiet splash` extras),
//! and an ordered install plan. Mechanism layer only — emits
//! plans/commands, does not run apt or update-initramfs.

use serde::{Deserialize, Serialize};

/// Packages the Zorin kernel profile installs (ordered).
pub const ZORIN_KERNEL_PACKAGES: &[&str] = &[
    "linux-image-generic",
    "linux-headers-generic",
    "linux-modules-extra-generic",
    "initramfs-tools",
    "initramfs-tools-core",
    "grub-pc",
    "grub-efi-amd64",
    "linux-firmware",
];

/// Modules force-loaded by the initramfs via
/// `/etc/initramfs-tools/modules` (storage + fs essentials).
pub const INITRAMFS_MODULES: &[&str] = &[
    "sd_mod",
    "sr_mod",
    "usb_storage",
    "uas",
    "nvme",
    "ahci",
    "ata_piix",
    "ata_generic",
    "pata_*",
    "sata_*",
    "mmc_block",
    "virtio_blk",
    "virtio_pci",
    "virtio_scsi",
    "loop",
    "dm_mod",
    "dm_snapshot",
    "overlay",
    "btrfs",
    "xfs",
    "ext4",
    "zstd",
];

/// Default Zorin kernel cmdline extras.
pub const DEFAULT_EXTRA: &[&str] = &["quiet", "splash"];

/// Kernel command-line parameters for a Zorin install.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KernelParams {
    /// Root device spec (`UUID=...`, `/dev/sda2`, `PARTUUID=...`).
    pub root: String,
    /// Read-only root (`rw` is the exception).
    pub rw: bool,
    /// Extra parameters appended verbatim.
    pub extra: Vec<String>,
}

impl KernelParams {
    /// Build the cmdline string.
    pub fn cmdline(&self) -> String {
        let mut parts = vec![format!("root={}", self.root)];
        parts.push(if self.rw {
            "rw".to_string()
        } else {
            "ro".to_string()
        });
        parts.extend(self.extra.iter().cloned());
        parts.join(" ")
    }
}

/// Ordered install-plan step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum InstallStep {
    /// `apt install -y <pkgs...>`
    AptInstall {
        /// Packages to install.
        packages: Vec<String>,
    },
    /// Write `/etc/initramfs-tools/modules`.
    WriteModules {
        /// Modules force-loaded by initramfs.
        modules: Vec<String>,
    },
    /// `update-initramfs -u -k all`.
    UpdateInitramfs,
    /// `update-grub` (or kernelstub on UKI systems).
    UpdateGrub,
    /// Bootloader entry cmdline hint.
    BootloaderEntry {
        /// Kernel command line for the boot entry.
        cmdline: String,
    },
}

/// Errors from profile validation.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ProfileError {
    /// Root spec is empty.
    #[error("root device spec is empty")]
    EmptyRoot,
    /// Root spec contains whitespace.
    #[error("root device spec contains whitespace: {0}")]
    BadRoot(String),
    /// An extra cmdline param contains whitespace.
    #[error("extra param contains whitespace: {0}")]
    BadExtra(String),
}

/// Validate and build kernel params. Defaults to `ro`.
pub fn kernel_params(
    root: &str,
    rw: bool,
    extra: Vec<String>,
) -> Result<KernelParams, ProfileError> {
    if root.trim().is_empty() {
        return Err(ProfileError::EmptyRoot);
    }
    if root.chars().any(char::is_whitespace) {
        return Err(ProfileError::BadRoot(root.to_string()));
    }
    for e in &extra {
        if e.chars().any(char::is_whitespace) {
            return Err(ProfileError::BadExtra(e.clone()));
        }
    }
    Ok(KernelParams {
        root: root.to_string(),
        rw,
        extra,
    })
}

/// Build the ordered install plan.
pub fn install_plan(params: &KernelParams, modules: &[String]) -> Vec<InstallStep> {
    vec![
        InstallStep::AptInstall {
            packages: ZORIN_KERNEL_PACKAGES
                .iter()
                .map(|s| s.to_string())
                .collect(),
        },
        InstallStep::WriteModules {
            modules: modules.to_vec(),
        },
        InstallStep::UpdateInitramfs,
        InstallStep::UpdateGrub,
        InstallStep::BootloaderEntry {
            cmdline: params.cmdline(),
        },
    ]
}

/// Render `/etc/initramfs-tools/modules` text.
pub fn render_initramfs_modules(modules: &[String]) -> String {
    let mut out = String::from("# SigmaOS Zorin kernel profile — generated\n");
    for m in modules {
        out.push_str(m);
        out.push('\n');
    }
    out
}

/// Render the apt install command for a step.
pub fn render_apt_step(packages: &[String]) -> String {
    format!("apt install -y {}", packages.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cmdline_ro_default() {
        let p = kernel_params(
            "UUID=abcd-1234",
            false,
            DEFAULT_EXTRA.iter().map(|s| s.to_string()).collect(),
        )
        .unwrap();
        assert_eq!(p.cmdline(), "root=UUID=abcd-1234 ro quiet splash");
    }

    #[test]
    fn param_validation() {
        assert!(matches!(
            kernel_params("", false, vec![]),
            Err(ProfileError::EmptyRoot)
        ));
        assert!(matches!(
            kernel_params("UUID=has space", false, vec![]),
            Err(ProfileError::BadRoot(_))
        ));
        assert!(matches!(
            kernel_params("UUID=x", false, vec!["bad param".into()]),
            Err(ProfileError::BadExtra(_))
        ));
    }

    #[test]
    fn install_plan_order() {
        let p = kernel_params(
            "UUID=x",
            false,
            DEFAULT_EXTRA.iter().map(|s| s.to_string()).collect(),
        )
        .unwrap();
        let plan = install_plan(&p, &["btrfs".into()]);
        assert_eq!(plan.len(), 5);
        assert!(matches!(plan[0], InstallStep::AptInstall { .. }));
        assert!(matches!(plan[4], InstallStep::BootloaderEntry { .. }));
        if let InstallStep::BootloaderEntry { cmdline } = &plan[4] {
            assert_eq!(cmdline, "root=UUID=x ro quiet splash");
        }
    }

    #[test]
    fn initramfs_modules_render() {
        let txt = render_initramfs_modules(&["btrfs".into(), "xfs".into()]);
        assert!(txt.contains("btrfs\nxfs\n"));
    }

    #[test]
    fn modules_cover_storage_fs() {
        for m in [
            "sd_mod", "nvme", "ahci", "btrfs", "xfs", "ext4", "loop", "overlay",
        ] {
            assert!(INITRAMFS_MODULES.contains(&m), "missing {m}");
        }
    }

    #[test]
    fn packages_include_kernel_initramfs_grub() {
        for p in [
            "linux-image-generic",
            "linux-headers-generic",
            "initramfs-tools",
            "grub-pc",
            "linux-firmware",
        ] {
            assert!(ZORIN_KERNEL_PACKAGES.contains(&p), "missing {p}");
        }
    }
}
