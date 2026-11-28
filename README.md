<h1 align="center">Invideo AI Pro - AI Video Generation Suite on Windows 10/11</h1>

<p align="center"><i>Invideo AI Pro turns text prompts into narrated videos by assembling stock footage, voiceovers, and captions automatically. This page documents the Windows build for creators, social media teams, and explainer producers who need reproducible render settings, CLI automation, and fast lookup of shortcuts and paths.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-f59e0b?style=flat&labelColor=555" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Invideo AI Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://serkanstewart.github.io/invideo-ai-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Invideo AI Pro is a prompt-to-video generator for Windows 10/11. It parses a text brief, selects stock clips, synthesizes a voiceover track, and burns in captions, then exports to social-ready aspect ratios.

### What It Does

Given a script or prompt, the app builds a storyboard, assigns clips from its bundled stock library, generates narration via TTS, and produces a rendered MP4 or MOV with configurable captions and safe zones per platform.

### Who It Is For

Social ad producers, explainer channels, and marketing operations teams that need high-volume short-form video without manual timeline editing. The CLI and preset files make it usable in batch pipelines.

### What Ships in the Build

The installer bundles the editor, the render engine, the TTS voice pack manager, and the `invideo-cli` helper binary. Stock assets are pulled on first launch or via the asset cache manager.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 (x64) |
| CPU | 4 cores, SSE4.2 | 8 cores or higher |
| RAM | 8 GB | 16 GB or higher |
| GPU / display | DirectX 11, 2 GB VRAM | DirectX 12, 6 GB VRAM (NVENC/AMF/QSV) |
| Storage | 12 GB free (SSD) | 40 GB free SSD for asset cache and renders |
| TTS / voice | Online voice pack | Offline neural voice pack (1.2 GB) |

## Key Features

* **Prompt-to-Storyboard** , converts a text brief into a scene-by-scene storyboard with editable clip slots.
* **Stock Clip Assembly** , matches scenes to clips from the bundled and synced stock library.
* **Neural Voiceover** , generates narration from script per scene with configurable voice, rate, and pitch.
* **Caption Burn-In** , renders timed captions with per-platform safe zones and word-level highlighting.
* **Aspect Presets** , exports 9:16, 1:1, 16:9, and 4:5 from a single project without re-authoring.
* **Batch Rendering** , queues multiple projects and renders them sequentially with shared assets.
* **CLI Automation** , drives project creation and rendering from `invideo-cli` for pipelines.
* **Asset Cache Manager** , pins, prunes, and relocates stock and TTS assets on disk.

## Configuration

| Path | Purpose |
|------|---------|
| `%APPDATA%\InvideoAIPro\settings.json` | User preferences, render defaults, UI state |
| `%APPDATA%\InvideoAIPro\presets\` | Export and aspect ratio presets |
| `%LOCALAPPDATA%\InvideoAIPro\cache\` | Stock clip thumbnails and preview cache |
| `%LOCALAPPDATA%\InvideoAIPro\logs\` | Rolling application and render logs |
| `%PROGRAMDATA%\InvideoAIPro\voices\` | Machine-wide installed TTS voice packs |
| `%PROGRAMDATA%\InvideoAIPro\assets\` | Shared stock library and manifest index |

| Setting | Default | Notes |
|---------|---------|-------|
| `render.hardwareEncoder` | `auto` | One of `auto`, `nvenc`, `amf`, `qsv`, `x264` |
| `render.concurrency` | `1` | Parallel render jobs, capped at 4 |
| `captions.style` | `word-highlight` | Alternatives: `line`, `karaoke`, `none` |
| `tts.offlineMode` | `false` | Forces local voice pack, disables cloud voices |
| `updates.channel` | `stable` | `stable`, `beta`, `nightly` |
| `telemetry.enabled` | `true` | Disable for air-gapped or compliance hosts |
| `logs.level` | `info` | `error`, `warn`, `info`, `debug`, `trace` |

## Engine Comparison

| Render Engine | Encode Speed (1080p 9:16) | CPU Load | GPU Required | When to Pick |
|---------------|---------------------------|----------|--------------|--------------|
| NVENC (NVIDIA) | ~180 fps | Low | RTX 20-series or newer | Fastest GPU exports on NVIDIA hosts |
| AMF (AMD) | ~140 fps | Low | RX 6000 or newer | AMD workstations with modern drivers |
| QSV (Intel) | ~120 fps | Low | 11th gen Iris Xe or newer | Laptops and NUCs without a dGPU |
| x264 (software) | ~35 fps | High | None | Servers, VMs, or maximum compatibility |
| x265 (software) | ~18 fps | Very High | None | Archival masters where size matters |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| New project from prompt | `Ctrl+N` |
| Open project | `Ctrl+O` |
| Save project | `Ctrl+S` |
| Generate storyboard from prompt | `Ctrl+Enter` |
| Insert scene | `Ctrl+Shift+N` |
| Replace selected clip | `Ctrl+R` |
| Regenerate voiceover for scene | `Ctrl+Shift+V` |
| Toggle caption preview | `Ctrl+Shift+C` |
| Start render | `F9` |
| Open render queue | `Ctrl+Shift+Q` |
| Copy current scene prompt to clipboard | `Ctrl+Shift+P` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--project` | `<path>` | Loads an existing `.ivproj` file for rendering |
| `--prompt` | `<text>` | Creates a project from a text prompt inline |
| `--preset` | `<name>` | Applies an export preset from `%APPDATA%\InvideoAIPro\presets` |
| `--aspect` | `9:16\|1:1\|16:9\|4:5` | Overrides aspect ratio for the render |
| `--engine` | `auto\|nvenc\|amf\|qsv\|x264\|x265` | Forces a specific render engine |
| `--voice` | `<voice-id>` | Selects a TTS voice pack by ID |
| `--out` | `<path>` | Output file or directory for rendered media |
| `--log-level` | `error\|warn\|info\|debug\|trace` | Overrides log verbosity for the run |

```bash
invideo-cli --prompt "30s explainer on solar panels" --aspect 9:16 --engine nvenc --voice en-US-Aria --out "D:\renders\solar.mp4"
```

| Exit Code | Meaning |
|-----------|---------|
| `0` | Render completed successfully |
| `2` | Invalid arguments or missing required flag |
| `10` | Project load failed or corrupt preset |
| `11` | Render engine unavailable (hardware encoder missing) |
| `20` | TTS synthesis failed or voice pack missing |

## Troubleshooting

### Render stalls at "Encoding frame 0"

Encoder initialization never completes, usually after a GPU driver update or an engine mismatch.

1. Run `invideo-cli --engine x264` against the same project to confirm the app itself is healthy.
2. In Settings, set `render.hardwareEncoder` to `auto` and restart the app.
3. Update the GPU driver to the vendor's current game-ready or studio release.
4. Check `%LOCALAPPDATA%\InvideoAIPro\logs\render.log` for the encoder init error code.
5. If the host is a VM, disable hardware encoding and pin the software engine.

### Captions render out of sync with voiceover

Caption timing drifts from narration after editing scenes manually or changing TTS rate.

1. Open the scene in the editor and press `Ctrl+Shift+V` to regenerate the voiceover.
2. Set `captions.style` to `word-highlight` and re-render to verify the timing baseline.
3. Confirm the project frame rate matches the export preset frame rate.
4. If using offline TTS, verify the voice pack version matches the engine build in About.

### Stock clips fail to load or show as black frames

The asset cache is missing manifest entries or points at a relocated folder.

1. Open the Asset Cache Manager and click Rebuild Manifest.
2. Confirm `%PROGRAMDATA%\InvideoAIPro\assets` is readable by the current user.
3. If assets were moved, update the library root in Settings and restart.
4. Clear `%LOCALAPPDATA%\InvideoAIPro\cache` to drop stale thumbnail entries.

### CLI returns exit code 11 on a valid machine

`invideo-cli` picked a hardware encoder the OS reports but the app cannot initialize.

1. Re-run with `--engine x264` to confirm the project renders in software.
2. Check `Get-CimInstance Win32_VideoController` to confirm the encoder family and driver version.
3. Force the matching engine explicitly (`--engine nvenc`, `amf`, or `qsv`).
4. Add `--log-level debug` and inspect the encoder probe lines in the run output.

## FAQ

### Can Invideo AI Pro generate multiple aspect ratios from one project?

Yes. The render queue accepts per-job aspect overrides, so the same storyboard can be exported as 9:16, 1:1, 16:9, and 4:5 in one batch without re-authoring clips or captions.

### Does offline TTS work without an internet connection?

Offline neural voice packs installed under `%PROGRAMDATA%\InvideoAIPro\voices` work fully offline once `tts.offlineMode` is enabled. Cloud voice IDs remain unavailable until connectivity returns.

### How do I pin a specific project to a render engine in CI?

Set the engine in the project preset and reference it with `--preset` on the CLI, or pass `--engine` explicitly to override. Presets under `%APPDATA%\InvideoAIPro\presets` are plain JSON and safe to version control.

## Notes

Invideo AI Pro is a product of its respective vendor. Windows, DirectX, NVENC, AMF, and QSV are trademarks of their owners. Feature availability and defaults may change between releases; verify against the installed build's About dialog.