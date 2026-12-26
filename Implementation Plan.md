# Nokia 2.1 (E2M) → Fully Functional Linux Device: Implementation Plan

> **Fast-Resume Memory:** Start new chats with [Memory.md](./Memory.md) for the compact chronological state, laptop-migration notes, and file-by-file index.  
> **Target:** Nura (postmarketOS / Alpine `edge`, kernel `7.1.3-msm89x7`) with Mainline Linux on Nokia 2.1 (`E2M` / `Dynamo2`)  
> **SoC:** Qualcomm Snapdragon 425 (MSM8917) · Adreno 308 (`a306a` / `0x03000620`) · 1 GB RAM (`~950 MiB` usable + `1024 MiB` `zstd` ZRAM) · 8 GB eMMC  
> **Host Machine:** Debian 13 Trixie (`x86_64`) · Custom rootless builder (`build-nura-rootfs.sh` via `apk.static` + `proot` + `fakeroot`) + `tether-boot.sh`  
> **Last Updated:** `2026-12-13` (Synced with `HEAD` `19c0da6d5`, Targets 1–6 & Standalone Internal eMMC Boot complete — `lk2nd` on `p7`, `mmcblk0p50` `/boot` `ext2`, `mmcblk0p63` `/` `5.1G`, Phosh UI + Megapixels live without SD card; see [Memory.md](./Memory.md) & [Nokia2.1_Partiton_Details.md](./Nokia2.1_Partiton_Details.md))

---

## Current Port Status Snapshot

| Subsystem | Current State | Notes / Next Action |
|:---|:---|:---|
| **lk2nd Secondary Bootloader** | ✅ **Flashed & Live (P1/P10.2–P10.3)** | `nura-build/output/lk2nd.img` (295 KB), `WITH_LK2ND_BOOT=1` (no `LK2ND_FORCE_FASTBOOT`), flashed to `boot` (`p7`); auto-boots internal eMMC |
| **Display & Display Lighting** | ✅ **Done (Archived P2/P5)** | Native `msm` DPU (`1a01000`) + `DSI-1` (`720x1280`) + `otm1290a{,-hlt}` + `pmi8950_wled` backlight/display lighting verified live |
| **Touchscreen & Buttons** | ✅ **Done (Archived P2)** | `focaltech,ft5426` on `blsp1_i2c3` (`0x38`), Vol Down (`gpio91`), Vol Up (`pm8937_resin`) |
| **Internal eMMC (`mmcblk0`)** | ✅ **Standalone Live (P3/P10.3)** | `sdhc_1` HS200 (`mmcblk0p1`–`p63`); `p50` (`cache`, `120M` `ext2`) → `/boot`, `p63` (`userdata`, `5.1G`, `3.6G` free) → `/` (`ext4`); microSD removed |
| **Rootfs & Packages** | ✅ **Built & Flashed (P9.3–P9.4)** | `nura-rootfs.img` (`2.2G` / `2200M`, `916` pkgs via `build-nura-rootfs.sh`), OpenRC, `zram0` (`1G`), Phosh + lockscreen unlock (`unix_chkpwd` `2755 root:shadow`), `sshd` |
| **USB Networking (`usb0`)** | ✅ **Done (Archived P3)** | `ci_hdrc.0` peripheral + `6c000.phy`, static `172.16.42.1/24` + `unudhcpd` + SSH |
| **Battery & Charging (`PMI8940`)** | ✅ **Target 1 (Archived P4)** | `qcom-battery` (`99%`, `4.269 V`, `32.0 °C`) & `qcom-smbchg-usb` (`[SDP]`, `500 mA` limit) verified live over SSH with zero SPMI/SRAM errors |
| **Adreno 308 GPU + DRM/KMS** | ✅ **Target 2 (Archived P5)** | `/dev/dri/card1` (`DSI-1` `720x1280`), `/dev/dri/renderD128` (`03000620`), `msm` + `otm1290a` active; `gpll0` clock-walk fixed (`sdcc1=199999951`); `gpll3` `.width = 4` (`598 MHz` max); `gx`/`cx_vfl` `PD_FLAG_NO_DEV_LINK` + `a3xx_irq()` logging + `GSK_RENDERER=cairo` / `FD_MESA_DEBUG="noblit,inorder"` + QRTR boot-stall fix; `phoc` + `phosh` active |
| **Audio (`ADSP` + `WCD` + PAs)** | ✅ **Target 3 (Archived P6)** | `adsp` PIL + `apr` + `wcd_codec` + dual `aw8738` (`gpio92`/`93`) + `was4761q` (`gpio94`) + `nokia-e2m` UCM2 synced in `overlay/` & verified live |
| **Wi-Fi, Bluetooth & GPS/Location** | ✅ **Target 4 (Archived P7)** | `wcn36xx` Wi-Fi (`wlan0`), `btqcomsmd` Bluetooth (`hci0`), and GPS/Location verified live on internal eMMC |
| **Camera (`CAMSS` + `CCI`)** | ✅ **Target 5 (Archived P8)** | `1b0c000.cci` + `1b34000.camss` + `s5k4h7.ko.zst` (rear `1-0010` `0x487b`, `3264×2448` `GBRG10P`) & `gc5025.ko.zst` (front `2-0037` `0x5025`, `2592×1944` `BGGR10P`); **Megapixels** (`nokia,e2m.conf` + `GSK_RENDERER=gl`) verified live |
| **Power Management & Rootfs Sync** | ✅ **Verified Live (P9.1–P9.4 Done; `cx_vfl` Pending)** | `clk/pd_ignore_unused` removed (`P9.1`), `s2idle` (`RESUMED_RC=0`), `build-nura-rootfs.sh` rebuild + Phosh unlock verified live; optional `cx_vfl` active voting/drain (`P9.2`) |
| **Standalone Boot & USB OTG** | ✅ **Standalone Boot Live (`P10.1` OTG Pending)** | Cold-booting standalone from eMMC without SD card (`STANDALONE_BOOT_VERIFIED`); optional `P10.1` real USB OTG extcon + `p10` (`1.3 GiB`) `/home/user` reclaim |

---

## Extracted Hardware Blueprint (Verified Against Stock DTS & Live Boots)

| Property | Value |
|:---|:---|
| `qcom,msm-id` | `<0x12F 0>` (`QCOM_ID_MSM8917`, 303 decimal) |
| `qcom,board-id` | `<0xA1 0>` (161 decimal) |
| PMICs (Stock MP DTS) | `qcom,pmic-id = <0x10019 0x20040 0x0 0x0>` (**PM8937** + **PMI8940**) |
| Battery Profiles (Stock DTS) | `FIH HE338COS` (4100 mAh, `batt-id-kohm = 100`, `4.4 V`) & `FIH HE341LISHEN` (4000 mAh, `batt-id-kohm = 200`, `4.4 V`) |
| Display Panel | Truly OTM1290A 720×1280 (`otm1290a_720p_video_txd_mp` / `hlt_mp`), `cont_splash_mem` @ `0x90001000`, backlight `&pmi8950_wled` |
| Touchscreen | FocalTech `ft5426` on `blsp1_i2c3` (`0x38`), IRQ `tlmm 65`, reset `tlmm 64` |
| Volume Down / Up | TLMM `gpio91` (active-low) / PM8937 `resin` node |
| SD Card Detect / eMMC | TLMM `gpio67` (`sdhc_2`, active-low) / `7824900.mmc` (`sdhc_1`, HS200, 63 partitions) |
| GPU | Adreno 308 (`qcom,adreno-306.32`, `qcom,chipid = <0x3000620>`, `a300_pm4.fw` / `a300_pfp.fw`) |
| Audio (Stock MP DTS) | `msm8x16_wcd` analog+digital + dual `AW87318` speaker PAs (`gpio92`/`gpio93`), `TPA2011D1` HAC (`gpio40`), `WAS4761Q` HP switch (`gpio94`), US/EU switch (`gpio63`) |
| Wireless | Qualcomm `WCN3620` (`&wcnss`, `&wcnss_iris`, `&wcnss_mem`) |
| Camera (Stock MP DTS) | `qcom,cci@1b0c000` (`cci_i2c0`/`cci_i2c1`), `sunny_8865` EEPROM clue, `camera@0` (rear), `camera@1`/`camera@2` (front) |
| Serial Console | `blsp1_uart2` (`78b0000.serial` / `ttyMSM0`, `115200`); stock uses `ttyHSL0,115200,n8` |

---

## Project Directory Layout

See [Current Project Repo Structure Guide.md](file:///home/giri/Projects/Temp2/Nokia/Current%20Project%20Repo%20Structure%20Guide.md) for the complete repository map. Key active paths:

- `dts/` & `linux/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dts` — Synced mainline kernel board DTS
- `dts/lk2nd-msm8917-nokia-e2m.dts` & `lk2nd/lk2nd/device/dts/msm8952/msm8917-nokia-e2m.dts` — Synced `lk2nd` board DTS
- `linux/drivers/power/supply/{qcom-smbchg.c,pmi8994_fg.c}` — Mainline PMIC charger and fuel-gauge drivers
- `linux/drivers/gpu/drm/panel/msm89x7-generated/` — Generated `panel-nokia-e2m-otm1290a{,-hlt}.c` & `.ko.zst` modules
- `archive/panels/otm1290a_720p_video_txd_mp/` — Preserved Qualcomm BSP panel source reference
- `stock/` & `backup/` — Extracted stock DTBs (`msm8917-e2m-mp.dts`), TWRP reference, and 1.9 GB stock eMMC partition backups
- `build-nura-rootfs.sh`, `tether-boot.sh`, `poweroff.sh` — Rootless rootfs build and RAM tether-boot scripts
- `nura-build/{rootfs,output}/` — Staged rootfs (`7.1.3-msm89x7`) and output images (`lk2nd.img`, `boot.img`, `nura-rootfs.img`)

---

## Phase Overview

```mermaid
flowchart TD
    ARC["✅ ARCHIVE: PHASES 0–9.4 + STANDALONE eMMC COMPLETE\nBattery · GPU/DRM · Audio · Wi-Fi/BT/GPS · Camera+Megapixels\nClean Rootfs + Phosh Unlock · p7 lk2nd + p50 /boot + p63 /"] --> T7
    T7["🔌 OPTIONAL TUNING (P9.2 / P10.1 / Reclaim)\ncx_vfl Idle Drain · USB OTG Extcon · p10 1.3G /home Reclaim"]
```

---

## Archive: Completed & Verified Live (Phases 0–8) ✅ ARCHIVED

> [!NOTE]
> The original Nov 22 plan assumed `pmbootstrap` end-to-end. In practice, the project adopted a faster rootless pipeline (`build-nura-rootfs.sh` using `apk.static` + `proot` + `fakeroot`) and `tether-boot.sh` for safe RAM testing, achieving full headless + `simpledrm` headed boot on microSD.

### Archive — Phase 0: Preparation & Stock Hardware Extraction ✅ COMPLETE

| Item | Outcome |
|:---|:---|
| Cross toolchains & tooling (`gcc-arm-none-eabi`, `aarch64-linux-gnu`, `dtc`, `abootimg`, `adb`, `fastboot`, `tools/venv`) | ✅ Installed & verified |
| Full stock partition backup (`backup/`, 23 `.img` files + `sha256sums.txt`, 1.9 GB) | ✅ Preserved |
| `lk2nd`, `linux` (`7.1.3-msm89x7`), and `linux-panel-drivers` repositories cloned | ✅ Complete |
| 19 DTBs extracted (`stock/dtbs/`); `15_..._E2M_MP.dtb` decompiled to `stock/dtbs/msm8917-e2m-mp.dts` (11,231 lines) | ✅ Complete |
| Board IDs (`0x12F` / `0xA1`), PMIC IDs (`PM8937` + `PMI8940`), GPIOs, and panel variants identified | ✅ Complete |

### Archive — Phase 1: `lk2nd` Secondary Bootloader ✅ COMPLETE

| Item | Outcome |
|:---|:---|
| Created `lk2nd/lk2nd/device/dts/msm8952/msm8917-nokia-e2m.dts` (synced with `dts/lk2nd-msm8917-nokia-e2m.dts`) & registered in `rules.mk` | ✅ Complete (`00eed2a78`) |
| Enabled `lk2nd,pass-simplefb`, `lk2nd,match-panel` (`txd_mp` + `hlt_mp`), and `gpio-keys` | ✅ Complete (`7f9bfef4a`) |
| Built `nura-build/output/lk2nd.img` (295 KB) and verified RAM tether-boot + `poweroff.sh` | ✅ Verified Live |

### Archive — Phase 2: Mainline Kernel DTS, Panel Drivers & Display/Touch Bring-up ✅ COMPLETE

| Item | Outcome |
|:---|:---|
| Created `msm8917-nokia-e2m.dts` (synced in `dts/` and `linux/arch/arm64/boot/dts/qcom/`) & registered in `Makefile` | ✅ Complete (`00eed2a78`) |
| Generated `panel-nokia-e2m-otm1290a{,-hlt}.c` via `linux-panel-drivers`; preserved original BSP code in `archive/` | ✅ Complete |
| Fixed continuous splash `simpledrm` handoff (`0x90001000`, `no-map`, MDSS clocks, `clk_ignore_unused pd_ignore_unused`, `consoleblank=0`, `/etc/local.d/unblank.start`) while keeping `&mdss`/`&mdss_dsi0` disabled and `module_blacklist=msm` | ✅ Verified Live (`7f9bfef4a`, `19c0da6d5`) |
| Enabled `focaltech,ft5426` touch (`blsp1_i2c3` `0x38`, `pm8937_l10`/`l6`) and Volume Up/Down keys | ✅ Verified Live (`19c0da6d5`) |

### Archive — Phase 3: Rootless Rootfs, eMMC, USB Networking & `wcn36xx` Registration ✅ COMPLETE

| Item | Outcome |
|:---|:---|
| Built rootless Alpine/postmarketOS `edge` builder `build-nura-rootfs.sh` → `nura-rootfs.img` (1.2 GB, `LABEL=pmOS_root`) + `boot.img` (32 MB, `pmos.stowaway`) | ✅ Complete (`19c0da6d5`) |
| Fixed `&xo_board` (19.2 MHz), `&sleep_clk` (32.768 kHz), and `sdhc_1` HS200/pinctrl/`rpmpd` → internal eMMC (`mmcblk0`, 63 partitions) healthy | ✅ Verified Live (`19c0da6d5`) |
| Verified `sdhc_2` microSD boot (`mmcblk1p1`), OpenRC `/sbin/init`, `zram0` (1024 MiB `zstd`), and BusyBox non-shadowing FHS layout | ✅ Verified Live (`19c0da6d5`) |
| Fixed USB PHY (`6c000.phy`) XO ref clock + `ci_hdrc.0` gadget + `usb0` static `172.16.42.1/24` + `unudhcpd` + `sshd` | ✅ Verified Live (`19c0da6d5`) |
| Enabled `&wcnss`, `&wcnss_iris` (`wcn3620`), `&wcnss_mem`, and fixed `msm-firmware-loader` symlinks (`wcn36xx` registered `wlan0`) | ✅ Verified Live (`19c0da6d5`) |

---

### Archive — Phase 4 (Target 1): Battery & Charging (`PMI8940`) ✅ COMPLETE

**Goal:** Enable accurate battery telemetry and safe charging on Nokia 2.1 before standalone (non-tethered) operation.

> [!NOTE]
> Stock DTS (`stock/dtbs/msm8917-e2m-mp.dts`) identifies **PM8937 + PMI8940** (`qcom,pmic-id = <0x10019 0x20040 0x0 0x0>`) and `PMI8950GUI - 2.0.0.16`, matching `pmi8950.dtsi` (`qcom,pmi8950-smbchg` + `qcom,pmi8996-fg`). Both `CONFIG_CHARGER_QCOM_SMBCHG=y` and `CONFIG_BATTERY_PMI8994_FG=y` were already built into `7.1.3-msm89x7`. No C driver patch was needed.

| Step | Action | Status |
|:---|:---|:---|
| 4.1 | Audit PMI8940 SPMI register offsets, IRQs, and FG SRAM layout (`sram_regs_rev3` vs `rev1`) against `qcom-smbchg.c` and `pmi8994_fg.c` | ✅ Archived |
| 4.2 | Extract voltage/current/termination thresholds and battery-ID handling for `FIH HE338COS` (4100 mAh) & `FIH HE341LISHEN` (4000 mAh) | ✅ Archived |
| 4.3 | Bind compatible `pmi8950` nodes safely in DTS with `simple-battery` (`4.35 V` float, `1.0 A` ceiling) | ✅ Archived |
| 4.4 | Compile DTB + package test image and verify via RAM tether-boot (`./tether-boot.sh`) | ✅ Archived |
| 4.5 | Verify `/sys/class/power_supply/*` (`qcom-battery` `99%`, `4.269 V`, `32.0 °C`; `qcom-smbchg-usb` `[SDP]`, `500 mA`, zero SPMI/SRAM faults) | ✅ Archived (Verified Live) |

---

### Archive — Phase 5 (Target 2): Adreno 308 GPU, Full DRM/KMS & Display Lighting ✅ COMPLETE

**Goal:** Enable Freedreno hardware acceleration (`/dev/dri/renderD128`), native `msm` DRM/KMS (`&mdss` + `otm1290a` panel), and `pmi8950_wled` display lighting without sacrificing display, USB SSH, or eMMC (`mmcblk0`) stability.

> [!NOTE]
> - `panel-nokia-e2m-otm1290a{,-hlt}.ko.zst` and `msm.ko.zst` are built in-tree (`ARCH=arm64 LLVM=-19`, `CONFIG_CFI_CLANG=y`, `CONFIG_SHADOW_CALL_STACK=y`, `.gnu.linkonce.this_module == 0x4c0`).
> - Resolved `gpll0` `mmcblk0` external abort (`msm_gpu.c:disable_clk()` → `19200000` `P_XO`, deleted `opp-400000000`), `gpll3` `700 MHz` floor clamp (`gcc-msm8917.c` `gpll3` `.width = 4`), GPU autosuspend `VDDCX` brownout (`adreno_gpu.c` `PD_FLAG_NO_DEV_LINK` `gx`/`cx_vfl` + `required-opps`), `a3xx_irq()` error logging, and Adreno GTK4/Mesa glitches (`adreno-quirks.sh`: `GSK_RENDERER=cairo`, `FD_MESA_DEBUG="noblit,inorder"`).
> - Disabled unused QRTR modem services (`rmtfs`, `msm-modem-uim-selection`, `msm-modem-wwan-port`, `modem-gnss`) in `build-nura-rootfs.sh` and on device, eliminating the ~45s boot stall and `node with id 0 not found in QRTR bus` errors.
> - **Confirmed Live (`2026-12-13`):** Display lighting/backlight (`pmi8950_wled`), `DSI-1` KMS, Adreno 308 (`598 MHz` scaling, zero hangs), and `phoc` + `phosh` UI all verified working via tether-boot.

| Step | Action | Status |
|:---|:---|:---|
| 5.1 | Verify `CONFIG_DRM_MSM=m`, GPU IOMMU (`&gpu_iommu`), `OXILI_GX_GDSC`, and `a300_{pm4,pfp}.fw` | ✅ Archived |
| 5.2 | Remove `module_blacklist=msm` from `extlinux.conf` / `bootimg.cfg` and fix `gfx3d`/`gpll0` clock walk (`msm_gpu.c` + `&gpu_opp_table`) | ✅ Archived |
| 5.3 | Rebuild `panel-nokia-e2m-otm1290a{,-hlt}.ko.zst`, `msm.ko.zst`, `msm8917-nokia-e2m.dtb`, and `nura-build/output/{boot.img,nura-rootfs.img}` cleanly | ✅ Archived |
| 5.4 | Verify cold boot on hardware: `/dev/dri/card1` (`DSI-1` `720x1280`), `/dev/dri/renderD128` (`03000620`), `pmi8950_wled` lighting, `sdcc1=199999951`, `mmcblk0` `138.2–151.7 MB/s`, `phoc`/`phosh`, and clean QRTR/GPU logs | ✅ Archived (Verified Live) |

---

### Archive — Phase 6 (Target 3): Audio (`ADSP`, `APR`, `WCD` Codec & Amplifiers) ✅ COMPLETE

**Goal:** Enable ALSA soundcard detection and audio routing for speaker, earpiece, headset, and microphones.

| Step | Action | Status |
|:---|:---|:---|
| 6.1 | Verify `adsp.mdt` / `adsp.b00`–`b14` exposure via `msm-firmware-loader` | ✅ Archived |
| 6.2 | Map Nokia 2.1 dual `awinic,aw8738` PAs (`gpio92`/`93`), `WAS4761Q` HP switch (`gpio94`), US/EU mic switch (`gpio63`), and `wcd_codec` supplies from `msm8917-e2m-mp.dts` | ✅ Archived |
| 6.3 | Enable `&adsp`, `&adsp_mem`, `&apr`, `&lpass_codec`, `&wcd_codec`, and `&sound` (`nokia-e2m`, `msm8937-qdsp6.dtsi`) in `msm8917-nokia-e2m.dts` | ✅ Archived |
| 6.4 | Configure ALSA UCM2 profiles (`nokia-e2m.conf` / `HiFi.conf`) and audio userspace packages on live rootfs *(persist overlay into `build-nura-rootfs.sh` in P9.3)* | ✅ Archived |
| 6.5 | Verify `card 0: nokiae2m`, `speaker-test`, `arecord`, and live audio via tether-boot | ✅ Archived (Verified Live) |

---

### Archive — Phase 7 (Target 4): Wi-Fi, Bluetooth & GPS/Location Runtime ✅ COMPLETE

**Goal:** Transition `wlan0` from `state DOWN` to functional Wi-Fi connectivity, bring up `btqcomsmd` Bluetooth, and verify GPS/location services.

| Step | Action | Status |
|:---|:---|:---|
| 7.1 | Verify WCNSS PIL boot and NV calibration loading via `msm-firmware-loader` | ✅ Archived |
| 7.2 | Configure RFKill and wireless/BT userspace stack on live rootfs *(persist packages into `build-nura-rootfs.sh` in P9.3)* | ✅ Archived |
| 7.3 | Verify `wlan0` UP, Wi-Fi scanning/association, and live connectivity via tether-boot | ✅ Archived (Verified Live) |
| 7.4 | Verify `btqcomsmd` Bluetooth and GPS/Location services working live via tether-boot (`2026-12-13`) | ✅ Archived (Verified Live) |

---

### Archive — Phase 8 (Target 5): Camera Subsystem (`CAMSS`, `CCI`, `S5K4H7` & `GC5025`) ✅ COMPLETE

**Goal:** Identify the Nokia 2.1 camera modules and configure mainline V4L2/CAMSS capture.

| Step | Action | Status |
|:---|:---|:---|
| 8.1 | Identify rear (**Samsung `S5K4H7`**, `0x487B` @ `1-0010`) and front (**GalaxyCore `GC5025`**, `0x5025` @ `2-0037`) sensors from `backup/vendor.img` & live CCI probe | ✅ Archived |
| 8.2 | Recover `cci_i2c0`/`cci_i2c1`, `MCLK0` (`gpio26`)/`MCLK2` (`gpio28`), reset/pwdn/vdig GPIOs (`gpio35`/`36`/`62`, `gpio39`/`40`), and `pm8937_l6`/`l22`/`l23` regulators | ✅ Archived |
| 8.3 | Port `s5k4h7.c` & `gc5025.c` (using factory tables from `libmmcamera_{s5k4h7,gc5025}.so`), build kCFI/SCS `.ko.zst` modules, and enable `&cci` + `&camss` in `msm8917-nokia-e2m.dts` | ✅ Archived |
| 8.4 | Verify `/dev/media0` topology (`qcom-camss`) and live RAW10 capture (`3264×2448` `9,987,840 B` rear; `2592×1944` `6,298,560 B` front) with zero kernel errors | ✅ Archived (Verified Live) |

---

## Active Roadmap (Remaining Targets: Phases 9–10)

---

### Phase 9 (Target 6) — Power Management, Suspend & Repo Rootfs Consolidation

**Goal:** Replace temporary boot workarounds, validate sleep/charging power management, and persist all live-verified userspace packages/overlays (`build-nura-rootfs.sh`) alongside the working Phosh UI.

| Step | Action | Status |
|:---|:---|:---|
| 9.1 | Audit and remove `clk_ignore_unused` and `pd_ignore_unused` once DRM, audio, and peripherals claim all required clocks/domains | ✅ Verified Live & Removed from `build-nura-rootfs.sh` |
| 9.2 | Verify suspend-to-RAM (`echo mem > /sys/power/state`), button/charger wakeups, active `cx_vfl` GPU corner voting, thermal zones, and idle battery drain | ✅ `s2idle` Suspend/Resume Verified Live (`RESUMED_RC=0`); drain/voting pending |
| 9.3 | Consolidate all validated kernel modules (`msm`, `otm1290a`, `s5k4h7`, `gc5025`), full `make modules_install`, `overlay/` UCM2/NM/Megapixels config, Phosh UI packages, deferred scripts/caches, and setuid/setgid permissions (`unix_chkpwd`, `dbus-daemon-launch-helper`) into `build-nura-rootfs.sh` | ✅ Done (`916` pkgs → `2200M` `nura-rootfs.img`, `SHA256` `OK`) |
| 9.4 | Verify 1 GB-RAM UI (`greetd`/`phrog`/`phoc`/`phosh` + lockscreen unlock `147147`) alongside `zram0` (1024 MiB `zstd`) in clean builds | ✅ Verified Live on Internal eMMC (`STANDALONE_BOOT_VERIFIED`) |

**Success Criterion:** Device suspends/resumes cleanly and clean `build-nura-rootfs.sh` rebuilds run full Phosh + Megapixels + Audio/Wi-Fi/BT/GPS inside 1 GB RAM.

---

### Phase 10 (Target 7) — Standalone Internal Deployment ✅ DONE & Optional USB OTG

**Goal:** Standalone internal eMMC boot without microSD (✅ Done), optional dynamic USB OTG host/peripheral switching (`10.1`).

> [!NOTE]
> **Boot Keys Behavior (`aboot` `p5` + `lk2nd` `p7`):** `Power + Vol Down` from power-off enters **Stock Fastboot (`E2M`)**; pressing `Vol Down` as the splash appears after `Power` enters **`lk2nd` Fastboot (`lk2nd-msm8952`)**; normal `Power` auto-boots Nura Linux (`p50` → `p63`).

| Step | Action | Status |
|:---|:---|:---|
| 10.1 | Replace `extcon-usb-dummy` + `dr_mode = "peripheral"` with real `&pmi8950_smbcharger` / USB-ID extcon and `dr_mode = "otg"` | ⏳ Optional Remaining |
| 10.2 | Verify production `lk2nd.img` (`WITH_LK2ND_BOOT=1`, no `LK2ND_FORCE_FASTBOOT`) | ✅ Done (`21e069a2...`) |
| 10.3 | Flash `lk2nd.img` to `boot` (`p7`), format `p50` (`cache`, `ext2` `/boot`) + flash `p63` (`userdata`, `5.1G` `/`) | ✅ Done (Internal eMMC, Zero GPT Edits) |
| 10.4 | Verify standalone cold boot without microSD: Phosh unlock, Wi-Fi, BT, Audio, Battery, GPU, Dual Cameras | ✅ Passed Live (`STANDALONE_BOOT_VERIFIED`) |

**Success Criterion:** ✅ Phone cold-boots standalone into Nura Linux + Phosh without SD card or host PC (USB OTG & `p10` reclaim optional).

---

## Hardware Risk Register

| Risk | Severity | Mitigation |
|:---|:---|:---|
| PMI8940 register mismatch vs `qcom,pmi8950-smbchg` / `qcom,pmi8996-fg` | **Resolved** *(Verified Live P4)* | Audited & verified live with zero SPMI/SRAM errors; keep conservative `simple-battery` limits (`4.35 V` / `1.0 A`) |
| Wrong float voltage / charge current harming battery | **Critical** | Enforce stock `max-voltage-uv` (`4.4 V` / `4.35 V` float) and conservative `constant-charge-current-max-microamp` in `simple-battery` |
| Unblacklisting `msm` DRM / GPU corner collapse | **Resolved** *(Verified Live P5)* | Fixed `gpll0` clock walk (`19.2 MHz`), `gpll3` `.width = 4`, and `gx`/`cx_vfl` `PD_FLAG_NO_DEV_LINK` |
| Flashing rootfs from stock Fastboot → soft-brick | **Critical** | Keep `backup/` untouched; always enter `lk2nd` Fastboot for rootfs/kernel writes |
| Clean `build-nura-rootfs.sh` rebuild dropping live SD packages/UCM2 | **Medium** | Consolidate live Audio UCM2, Wi-Fi/BT, GPS/location, and Phosh packages into `build-nura-rootfs.sh` (Phase 9.3) before standalone deploy |
| Host or target OOM with 1 GB RAM UI | **Medium** | Keep `zram0` = 1024 MiB `zstd` (`zram-init`) and keep `GSK_RENDERER=cairo` + `FD_MESA_DEBUG="noblit,inorder"` |

---

## Reference Links

| Resource | Path / URL |
|:---|:---|
| Project Memory & Fast-Resume Log | [Memory.md](./Memory.md) |
| Updates & Source Gap Analysis | [Updates.txt](./Updates.txt) |
| Deep Analysis & Resolved Blockers | [Nokia_NuraLinux_DeepAnalysis.md](file:///home/giri/Projects/Temp2/Nokia/Nokia_NuraLinux_DeepAnalysis.md) |
| Repo Structure Guide | [Current Project Repo Structure Guide.md](file:///home/giri/Projects/Temp2/Nokia/Current%20Project%20Repo%20Structure%20Guide.md) |
| Granular Execution Tasks | [Granular Task.md](file:///home/giri/Projects/Temp2/Nokia/Granular%20Task.md) |
| Qualcomm SMB Charger Driver | [qcom-smbchg.c](file:///home/giri/Projects/Temp2/Nokia/linux/drivers/power/supply/qcom-smbchg.c) |
| PMI8994/8996 Fuel Gauge Driver | [pmi8994_fg.c](file:///home/giri/Projects/Temp2/Nokia/linux/drivers/power/supply/pmi8994_fg.c) |
| Upstream PMI8950 DTSI | [pmi8950.dtsi](file:///home/giri/Projects/Temp2/Nokia/linux/arch/arm64/boot/dts/qcom/pmi8950.dtsi) |
| Stock Nokia E2M MP DTS | [msm8917-e2m-mp.dts](file:///home/giri/Projects/Temp2/Nokia/stock/dtbs/msm8917-e2m-mp.dts) |
| Active Nokia E2M Kernel DTS | [msm8917-nokia-e2m.dts](file:///home/giri/Projects/Temp2/Nokia/linux/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dts) |
| Community / Upstream Repos | `github.com/msm8916-mainline/lk2nd` · `github.com/msm89x7-mainline/linux` · `github.com/msm89x7-mainline/alsa-ucm-conf` |
