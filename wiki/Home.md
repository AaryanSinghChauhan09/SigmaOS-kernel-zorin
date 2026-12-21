# SigmaOS-kernel-zorin

Zorin OS kernel meta‑component for SigmaOS. Installs linux-image-5.15 from the Ubuntu/Zorin archives and applies the Zorin boot‑parameters (quiet splash, vt.global_cursor=0, etc.).

## Overview

`SigmaOS-kernel-zorin` — Zorin OS kernel meta‑component for SigmaOS. Installs linux-image-5.15 from the Ubuntu/Zorin archives and applies the Zorin boot‑parameters (quiet splash, vt.global_cursor=0, etc.). It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
