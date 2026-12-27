# SigmaOS-kernel-zorin

Zorin kernel meta-component — apt package plan, initramfs modules,
kernel command line. Zorin member of the `SigmaOS-kernel-<distro>`
variant family.

- **Category:** Boot / Kernel
- **Language:** Rust
- **Provides:** kernel, zorin-kernel-profile, initramfs-plan, kernel-cmdline

## What it does

- **`ZORIN_KERNEL_PACKAGES`** — ordered apt set:
  `linux-image-generic linux-headers-generic
  linux-modules-extra-generic initramfs-tools initramfs-tools-core
  grub-pc grub-efi-amd64 linux-firmware`.
- **`INITRAMFS_MODULES`** — `/etc/initramfs-tools/modules` entries
  (sd_mod/sr_mod/usb_storage/uas/nvme/ahci/ata/pata/sata/mmc/
  virtio/loop/dm/overlay/btrfs/xfs/ext4/zstd).
- **`KernelParams`** — root spec + **`ro` default** +
  `DEFAULT_EXTRA` (`quiet splash`); `--no-defaults`/`--extra`
  overrides; whitespace rejected.
- **`install_plan`** — ordered `InstallStep`s: apt → modules →
  `update-initramfs -u -k all` → `update-grub` → bootloader cmdline.
- **`render_initramfs_modules`/`render_apt_step`** — config/command
  text.

## CLI

```sh
sigmaos-kernel-zorin params 'UUID=1234-ABCD' --extra foo=bar
sigmaos-kernel-zorin plan 'UUID=x' --rw
sigmaos-kernel-zorin modules|conf|packages|demo
```

## Honest limits

Plan/config *generation* only — does not run apt, update-initramfs,
or update-grub. Replaces the placeholder `State` machine with a real
tested implementation (siblings: `SigmaOS-kernel-ubuntu`,
`SigmaOS-kernel-debian`, `SigmaOS-kernel-mint`,
`SigmaOS-kernel-fedora`, `SigmaOS-kernel-arch`,
`SigmaOS-kernel-gentoo`).

## Build & Test

```sh
cargo build
cargo test
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
```

Part of the [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS)
multi-repository component ecosystem.

## License

GPL-3.0-or-later — see [LICENSE](LICENSE).
