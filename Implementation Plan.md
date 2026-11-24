# Nokia 2.1 (E2M) → Fully Functional Linux Device: Implementation Plan

> **Target:** Nura (postmarketOS) with Mainline Linux on Nokia 2.1 (E2M / Dynamo2)  
> **SoC:** Qualcomm Snapdragon 425 (MSM8917) · 1 GB RAM · 8 GB eMMC  
> **Host Machine:** Debian 13 Trixie (x86_64) · 7.6 GB RAM · 29 GB root / 64 GB home  
> **Goal:** A daily-driveable, headed Linux phone running a lightweight Wayland DE (Sxmo / XFCE4-OTG)

---

## Extracted Hardware Blueprint (Already Done ✅)

| Property | Value |
|:---|:---|
| `qcom,msm-id` | `<0x12F 0>` (MSM8917 = 303 decimal) |
| `qcom,board-id` | `<0xA1 0>` (161 decimal) |
| PMIC | PM8937 (`0x10019`) + PMI8940 (`0x20040`) |
| Volume Down GPIO | TLMM gpio91 (active-low) |
| Volume Up | PMIC resin (PM8937 resin node) |
| SD card-detect GPIO | TLMM gpio67 |
| eMMC partition `boot` | `/dev/block/bootdevice/by-name/boot` |
| Kernel cmdline (stock) | `ttyHSL0,115200,n8`, bootdevice `7824900.sdhci` |

---

## Project Directory Layout

```
/home/Shaba/Projects/Nokia/
├── lk2nd/                             ← Secondary bootloader repo
│   └── lk2nd/device/dts/msm8952/
│       ├── msm8917-nokia-e2m.dts     ← E2M board file (CREATED)
│       └── rules.mk                  ← E2M DTB registered (DONE)
├── linux/                             ← msm89x7 mainline kernel
│   └── arch/arm64/boot/dts/qcom/
│       ├── msm8917-nokia-e2m.dts     ← Headless kernel DTS (CREATED)
│       ├── Makefile                   ← E2M DTB registered (DONE)
│       ├── msm8917.dtsi               ← SoC base (upstream, DO NOT EDIT)
│       └── pm8937.dtsi                ← PMIC definitions
├── stock/
│   ├── twrp_device_fih_E2M/
│   │   └── prebuilt/zImage-dtb       ← Stock kernel blob (reference)
│   └── dtbs/
│       ├── msm8917-e2m-mp.dts        ← DECOMPILED stock DTS (reference)
│       └── 10–15_*.dtb               ← E2M stage DTBs
└── tools/
    ├── venv/                          ← Python env (extract-dtb, fdt, pyfdt)
    └── parse_dtbs.py
```

---

## Phase Overview

```mermaid
flowchart TD
    A["✅ PHASE 0\nPreparation\nCOMPLETE"] --> B
    B["🔧 PHASE 1\nlk2nd Bootloader\nCompile & Test-Boot"] --> C
    C["🔧 PHASE 2\nHeadless Kernel DTB\nCompile & Test"] --> D
    D["🔧 PHASE 3\npmbootstrap Init\nHeadless Nura Boot"] --> E
    E["🔧 PHASE 4\nHeaded Bring-up\nDisplay + Touch + GPU"] --> F
    F["🔧 PHASE 5\nWireless & Audio\nFirmware Extraction"] --> G
    G["🏁 PHASE 6\nPermanent Flash\nUI Selection"]
```

---

## Phase 0 — Preparation ✅ COMPLETE

| Item | Status |
|:---|:---|
| All global tools installed: `gcc-arm-none-eabi` v14.2, `gcc-aarch64-linux-gnu` v14.2, `dtc` v1.7.2, `adb`, `fastboot`, `pmbootstrap` v3.1.0 | ✅ |
| `lk2nd` repo cloned to `Nokia/lk2nd/` | ✅ |
| `msm89x7-mainline/linux` kernel cloned to `Nokia/linux/` | ✅ |
| Stock E2M DTBs extracted from `prebuilt/zImage-dtb` (19 DTBs, 6 are E2M-specific) | ✅ |
| E2M Mass Production DTB decompiled to readable `.dts` (708 KB) | ✅ |
| Hardware IDs extracted: msm-id `0x12F`, board-id `0xA1`, PMIC PM8937+PMI8940 | ✅ |
| Nokia E2M board file created in `lk2nd/device/dts/msm8952/` | ✅ |
| Nokia E2M headless kernel DTS created in `linux/arch/arm64/boot/dts/qcom/` | ✅ |
| Both `rules.mk` and kernel `Makefile` updated to include E2M DTB | ✅ |

---

## Phase 1 — lk2nd Secondary Bootloader

**Goal:** Compile `lk2nd` with Nokia E2M board support and tether-boot it into RAM to verify the phone is correctly identified — without flashing anything permanently.

**Why first:** Nokia's stock bootloader cannot cleanly pass a Device Tree to mainline Linux. `lk2nd` is the bridge. Without it verified, all further kernel work is blocked.

| Step | Action |
|:---|:---|
| 1.1 | Verify board IDs match your physical unit via `fastboot getvar all` from stock Fastboot |
| 1.2 | Build `lk2nd` with debug flags: `DEBUG_FBCON=1 LK2ND_FORCE_FASTBOOT=1` |
| 1.3 | Tether-boot `lk2nd.img` via `fastboot boot` (RAM only — 100% safe) |
| 1.4 | Verify: phone enters `lk2nd` Fastboot menu; `fastboot getvar all` shows `nokia,e2m` |

**Success Criterion:** `fastboot getvar lk2nd:board` returns `nokia,e2m`.

---

## Phase 2 — Headless Mainline Kernel & DTB

**Goal:** Compile the mainline kernel and E2M Device Tree; verify zero build errors.

**Why headless first:** Eliminates 80% of failure points. No display/touch/audio means far fewer drivers to get right for first boot. USB serial console enables live debugging.

| Step | Action |
|:---|:---|
| 2.1 | Apply `msm89x7` kernel `defconfig` |
| 2.2 | DTB-only compile test: `make ARCH=arm64 CROSS_COMPILE=aarch64-linux-gnu- qcom/msm8917-nokia-e2m.dtb` |
| 2.3 | Full kernel compile via `pmbootstrap build linux-postmarketos-qcom-msm89x7 --envkernel` |
| 2.4 | Verify: zero errors; `msm8917-nokia-e2m.dtb` present in built package |

**Success Criterion:** DTB compiles with zero errors; `file` command confirms Device Tree Blob.

---

## Phase 3 — pmbootstrap: Headless Nura OS Image

**Goal:** Build a complete headless Alpine Linux rootfs and tether-boot it; SSH into the phone over USB.

| Step | Action |
|:---|:---|
| 3.1 | `pmbootstrap init` → channel: `edge`, vendor: `qcom`, device: `msm89x7`, UI: `none` |
| 3.2 | Enable extra package: `postmarketos-mkinitfs-hook-debug-shell` |
| 3.3 | Build rootfs: `pmbootstrap install --no-fde` |
| 3.4 | Tether-boot sequence: load `lk2nd` (stock Fastboot) → then `pmbootstrap flasher boot` |
| 3.5 | Host: `ip a` → `usb0` with `172.16.42.x` → `ssh user@172.16.42.1` |
| 3.6 | Inside Nura: `uname -a`, `lsblk`, `dmesg | grep -iE "err\|fail"` |

**Success Criterion:** SSH connects; `uname -r` shows mainline kernel; `lsblk` shows eMMC partitions; zero critical dmesg errors.

---

## Phase 4 — Headed Bring-up (Display · Touch · GPU)

**Goal:** Identify and enable the Nokia 2.1's display panel and touchscreen; boot to a graphical screen.

> [!WARNING]
> **Keep USB SSH alive throughout Phase 4.** A broken panel driver shows only a black screen. SSH over USB is the only debug path without soldering a UART cable.

| Step | Action |
|:---|:---|
| 4.1 | From stock Android: `adb shell cat /proc/cmdline \| grep panel` → note panel string |
| 4.2 | Identify touchscreen IC: `adb shell cat /proc/bus/input/devices` |
| 4.3 | Clone `linux-panel-drivers` + `linux-mdss-dsi-panel-driver-generator` (`--recursive`) |
| 4.4 | Auto-generate mainline panel C driver from stock E2M DTB |
| 4.5 | Add `panel`, `mdss`, `dsi0`, `backlight` nodes to `msm8917-nokia-e2m.dts` |
| 4.6 | Add panel compatible string to `lk2nd` board file (panel detection hook) |
| 4.7 | Add touchscreen I2C node (chip-matched mainline driver) to DTS |
| 4.8 | Enable GPU (Freedreno Adreno 308) node; supply GPU `.fw` from stock |
| 4.9 | Full rebuild + tether-boot; verify via `dmesg \| grep -iE "drm\|dsi\|panel"` |

**Success Criterion:** Screen lights up; `evtest` prints `ABS_MT_POSITION` events on tap; `/dev/dri/renderD128` exists.

---

## Phase 5 — Wireless, Audio & Battery

**Goal:** Extract Qualcomm proprietary firmware blobs from stock Android and enable Wi-Fi, BT, audio, and battery charging in Nura.

| Step | Action |
|:---|:---|
| 5.1 | Boot stock Android; `adb pull /vendor/firmware_mnt/image/ ./stock-firmware/` |
| 5.2 | Copy WCNSS Wi-Fi/BT + ADSP audio + Adreno GPU firmware to Nura `/lib/firmware/qcom/` |
| 5.3 | Enable PMI8940 charger + BMS DTS nodes for battery charging |
| 5.4 | Add UCM audio profiles from `msm89x7-mainline/alsa-ucm-conf` |
| 5.5 | Test: `nmcli device wifi list`; `speaker-test -t wav -c 2`; `cat /sys/class/power_supply/*/capacity` |

**Success Criterion:** Wi-Fi networks listed; audio plays; battery percentage reported; charges safely.

---

## Phase 6 — Permanent Flash, UI & Hardening

**Goal:** Flash `lk2nd` permanently, install Nura to microSD (safest), select a 1 GB-RAM-friendly UI.

> [!CAUTION]
> **Never flash the rootfs from Nokia's stock Fastboot.** Always enter `lk2nd` Fastboot first by holding Volume Down immediately after the vibrate/logo on reboot.

| Step | Action |
|:---|:---|
| 6.1 | Rebuild `lk2nd` WITHOUT `LK2ND_FORCE_FASTBOOT=1` (auto-boots Linux) |
| 6.2 | From stock Fastboot: `fastboot flash boot build-lk2nd-msm8952/lk2nd.img` |
| 6.3 | Immediately hold Volume Down → enter `lk2nd` Fastboot |
| 6.4 | Install rootfs to microSD: `pmbootstrap install --no-fde --sdcard=/dev/sdX` |
| 6.5 | From `lk2nd` Fastboot: `pmbootstrap flasher flash_kernel` → `fastboot reboot` |
| 6.6 | Configure UI: **Sxmo** (~200 MB idle) for phone use or **XFCE4** for OTG use |
| 6.7 | Enable ZRAM: `apk add zram-init && rc-update add zram-init default` |
| 6.8 | Configure Wi-Fi via `nmcli` for wireless SSH |

**Success Criterion:** Phone boots headless with no PC; SSH over Wi-Fi works; ZRAM active; battery drains normally.

---

## Hardware Risk Register

| Risk | Severity | Mitigation |
|:---|:---|:---|
| `lk2nd` does not detect `nokia,e2m` board string | High | Cross-check `lk2nd,match-device` strings against `fastboot getvar all` output from your unit |
| Panel init commands wrong → black screen | High | Keep USB SSH alive; `dmesg \| grep drm`; use panel generator output verbatim |
| Flashing rootfs from stock Fastboot → soft-brick | Critical | Always use `lk2nd` Fastboot for rootfs operations |
| Touchscreen IC variant (Nokia used multiple suppliers) | Medium | Check `adb shell` input devices *before* writing DTS touchscreen node |
| Host OOM during kernel compile | Medium | Use `pmbootstrap --jobs 2`; close browser tabs |
| SD card not detected (cd-gpio polarity) | Medium | Cross-check gpio67 polarity in stock DTS vs mainline `GPIO_ACTIVE_HIGH` |

---

## Reference Links

| Resource | URL |
|:---|:---|
| lk2nd repo | `github.com/msm8916-mainline/lk2nd` |
| msm89x7 mainline kernel | `github.com/msm89x7-mainline/linux` |
| Panel driver generator | `github.com/msm89x7-mainline/linux-panel-drivers` |
| ALSA UCM audio config | `github.com/msm89x7-mainline/alsa-ucm-conf` |
| Community Matrix chat | `#msm8937-mainline:kde.org` |
| FOSDEM 2022 porting talk | `youtube.com/watch?v=-2UYZrXJaIA` |
| TWRP device tree (reference) | `github.com/Edward-Recovery-Lab/twrp_device_fih_E2M` |
