# 📁 Current Project Repo Structure Guide
## Nokia 2.1 (E2M) — Nura Linux Porting Project

> **Fast-Resume Memory:** See [Memory.md](./Memory.md) for the compact chronological log, low-token state summary, and laptop-migration notes.  
> **Device:** Nokia 2.1 (`E2M` / `Dynamo2`) · SoC: Qualcomm MSM8917 · Adreno 308 · 1 GB RAM · 8 GB eMMC  
> **Goal:** Run mainline Linux (Nura / PostmarketOS `7.1.3-msm89x7`) natively on Nokia 2.1  
> **Last Updated:** `2026-12-13` (Synced with `HEAD` `19c0da6d5`, **Standalone Internal eMMC Nura Linux Live** — Phosh UI, Megapixels dual cameras, complete `backup/` + `backup/extra_nv/` backups, `Nokia2.1_Partiton_Details.md`, and [Memory.md](./Memory.md))

---

## 🗺️ Repository Map

```text
/home/giri/Projects/Temp2/Nokia/
│
├── 📁 archive/                              ← Preserved Qualcomm BSP panel code (DO NOT DELETE)
│   └── panels/
│       └── otm1290a_720p_video_txd_mp/
│           ├── lk_panel_otm1290a_720p_video_txd_mp.h
│           ├── panel-otm1290a-txd-mp.c
│           ├── panel-otm1290a-txd-mp.dtsi
│           └── panel-simple-otm1290a-txd-mp.c
│
├── 📁 backup/                               ← Full Nokia 2.1 stock partition images (1.9 GB, gitignored)
│   ├── aboot.img                            ← Stock Android bootloader
│   ├── boot.img                             ← Stock Android boot image (16 MB)
│   ├── stock_boot_full.img                  ← Full stock boot image with embedded DTBs (16 MB)
│   ├── system.img         (1.3 GB)          ← Stock Android system partition
│   ├── vendor.img         (320 MB)          ← Stock Android vendor partition
│   ├── modem.img          (84 MB)           ← Qualcomm modem/WCNSS/ADSP firmware (AMSS)
│   ├── persist.img        (28 MB)           ← PMIC/NV/Wi-Fi calibration data
│   ├── recovery.img       (24 MB)           ← Stock recovery image
│   ├── dsp.img            (16 MB)           ← Digital signal processor firmware
│   ├── splash.img         (4 MB)            ← Boot splash screen image
│   ├── tz.img             (2 MB)            ← Qualcomm TrustZone (ARM TF-A)
│   ├── fsg.img            (1.5 MB)          ← Factory firmware store
│   ├── modemst1.img / modemst2.img (1.5 MB each) ← Modem NV storage
│   ├── cmnlib.img / cmnlib64.img (1 MB each)     ← QSEE common libraries
│   ├── keymaster.img      (1 MB)            ← Keymaster TEE app
│   ├── lk2nd_part.img     (512 KB)          ← Partition snapshot
│   ├── rpm.img            (512 KB)          ← Resource Power Manager firmware
│   ├── sbl1.img           (512 KB)          ← Secondary boot loader stage 1
│   ├── devcfg.img         (256 KB)          ← Qualcomm device hardware config
│   ├── fsc.img            (1 KB)            ← Filesystem credentials
│   └── sha256sums.txt                       ← Integrity checksums for all backup images
│
├── 📁 dts/                                  ← Root-level working copies of custom DTS files (synced to trees)
│   ├── msm8917-nokia-e2m.dts                ← Mainline kernel DTS (synced w/ linux/)
│   └── lk2nd-msm8917-nokia-e2m.dts          ← lk2nd bootloader DTS (synced w/ lk2nd/)
│
├── 📁 linux/                                ← Mainline Linux kernel tree (7.1.3-msm89x7 fork)
│   ├── .config                              ← Active 7.1.3-msm89x7 config (matches rootfs/boot/config)
│   ├── arch/arm64/
│   │   ├── boot/dts/qcom/
│   │   │   ├── msm8917-nokia-e2m.dts        ← ACTIVE Nokia 2.1 kernel DTS
│   │   │   ├── msm8917-nokia-e2m.dtb        ← Compiled DTB output (gitignored)
│   │   │   ├── Makefile                     ← Registers msm8917-nokia-e2m.dtb
│   │   │   ├── msm8917.dtsi                 ← MSM8917 SoC base (upstream)
│   │   │   ├── msm8937-qdsp6.dtsi           ← QDSP6/APR/audio DAI reference
│   │   │   ├── pm8937.dtsi                  ← PM8937 PMIC base (upstream)
│   │   │   └── pmi8950.dtsi                 ← PMI8950 PMIC base (upstream; PMI8940 compat target)
│   │   └── configs/
│   │       ├── defconfig                    ← ARM64 generic defconfig
│   │       ├── msm8916_defconfig            ← Qualcomm MSM89xx defconfig (lacks SMBCHG/FG flags)
│   │       └── pmos.config                  ← postmarketOS Kconfig fragment
│   └── drivers/
│   │   ├── clk/qcom/gcc-msm8917.c           ← gpll3 postdiv .width = 4 fix (fixes 700 MHz clamp)
│   │   ├── gpu/drm/msm/                     ← Native msm DRM/KMS + Adreno 308 (gpll0/gx/cx_vfl/irq fixes; msm.ko.zst)
│   │   ├── gpu/drm/panel/msm89x7-generated/ ← Generated Nokia E2M panel drivers + Kconfig/Makefile
│       │   ├── panel-nokia-e2m-otm1290a.c / .ko / .ko.zst     ← OTM1290A TXD variant
│       │   ├── panel-nokia-e2m-otm1290a-hlt.c / .ko / .ko.zst ← OTM1290A HLT variant
│       │   └── [other msm89x7 device panels]
│       └── power/supply/
│           ├── qcom-smbchg.c / .h           ← Mainline SMB charger driver (PMI8940 target)
│           └── pmi8994_fg.c                 ← Mainline FG driver (PMI8940 target)
│
├── 📁 linux-panel-drivers/                  ← Downstream-to-mainline panel driver generator repo
│   ├── config/nokia-e2m.sh                  ← Nokia E2M TXD/HLT panel mapping
│   ├── dtb/nokia-e2m.dtb                    ← Stock E2M DTB copy for generator (gitignored)
│   ├── linux-mdss-dsi-panel-driver-generator/ ← Python generator submodule
│   ├── out/nokia-e2m/                       ← Extracted panel sources & intermediate dtsi/c
│   ├── generate.sh                          ← Panel driver generation script
│   └── README.md
│
├── 📁 lk2nd/                                ← Little Kernel 2nd secondary bootloader source
│   ├── lk2nd/device/dts/msm8952/
│   │   ├── msm8917-nokia-e2m.dts            ← ACTIVE Nokia E2M lk2nd board DTS
│   │   └── rules.mk                         ← Registers msm8917-nokia-e2m.dtb
│   ├── build-lk2nd-msm8952/                 ← Compiled lk2nd build artifacts (gitignored)
│   │   └── lk2nd.img                        ← Built lk2nd image (295 KB)
│   ├── app/aboot/                           ← Fastboot / Android boot handoff
│   └── arch/arm/
│
├── 📁 Mass Storage Logs/                    ← Device PMOS_LOGS dump (gitignored)
│   ├── dmesg.txt                            ← Live 7.1.3-msm89x7 boot log (63 eMMC parts, simpledrm)
│   ├── cmdline.txt / blkid.txt / partitions.txt / fdt.dtb / pmOS_init.txt / README.txt / _info
│   └── nokia-e2m-edge-7.1.3-msm89x7.tar.gz  ← Compressed initramfs diagnostic archive
│
├── 📁 nura-build/                           ← Build workspace — staged rootfs & output images
│   ├── output/                              ← Flashable / tether-bootable artifacts
│   │   ├── boot.img          (32 MB)        ← Kernel + initramfs + DTB + cmdline (gitignored)
│   │   ├── lk2nd.img         (295 KB)       ← Secondary bootloader binary (gitignored)
│   │   ├── nura-rootfs.img   (2.2 GB)       ← Ext4 root filesystem, flashed cleanly to eMMC p63 (gitignored)
│   │   └── SHA256SUMS.txt                   ← Tracked checksums for output images
│   └── rootfs/                              ← Staged Alpine/postmarketOS rootfs tree (gitignored)
│       ├── boot/
│       │   ├── vmlinuz / initramfs / linux.efi / System.map / config
│       │   ├── msm8917-nokia-e2m.dtb        ← Nokia E2M compiled DTB
│       │   ├── dtbs/qcom/                   ← Qualcomm DTBs
│       │   └── extlinux/extlinux.conf       ← Boot menu & kernel cmdline
│       ├── etc/local.d/unblank.start        ← Console unblank startup hook
│       ├── usr/lib/modules/7.1.3-msm89x7/   ← Kernel modules + overlaid OTM1290A `.ko.zst`
│       ├── usr/lib/firmware/qcom/           ← Packaged Adreno/WCNSS base firmware
│       └── bin/ sbin/ usr/ lib/ etc/ home/ root/ dev/ proc/ sys/
│
├── 📁 stock/                                ← Decompiled stock DTS, extracted DTBs & TWRP reference
│   ├── dtbs/
│   │   ├── 00_kernel                        ← Raw stock kernel blob (zImage+dtb)
│   │   ├── 01–09_*.dtb                      ← Generic MSM8917-PMI8940 MTP & EVW variant DTBs (gitignored)
│   │   ├── 10–15_*_E2M_*.dtb                ← E2M EVT1/EVT2/DVT1/DVT2/PVT/MP DTBs (gitignored)
│   │   ├── 16–19_*.dtb                      ← Reference MSM8952 QRD/CDP/MTP DTBs (gitignored)
│   │   └── msm8917-e2m-mp.dts               ← Tracked decompiled E2M Mass Production DTS (11,231 lines)
│   ├── twrp_device_fih_E2M/                 ← Tracked TWRP device tree reference
│   ├── twrp_e2m.img           (24 MB)       ← Reference TWRP image (gitignored)
│   └── twrp_inspect/                        ← Unpacked TWRP zImage/initrd/dtbs (partially gitignored)
│
├── 📁 tools/                                ← DTB analysis helpers & Python venv
│   ├── parse_dtbs.py                        ← E2M DTB parser script
│   └── venv/                                ← Python 3.13 venv (`extract-dtb`, `fdt`, `pydtc`, gitignored)
│
├── 📄 build-nura-rootfs.sh                  ← Master rootless rootfs + boot.img builder (`apk.static`+`proot`)
├── 📄 tether-boot.sh                        ← Automated two-stage RAM tether-boot runner
├── 📄 poweroff.sh                           ← Clean device power-off via lk2nd fastboot
├── 📄 README.md                             ← Project overview, specs, and quickstart commands
├── 📄 Memory.md                             ← Canonical low-token history log, state & migration guide
├── 📄 Implementation Plan.md                ← Porting architecture, archived baseline & active targets
├── 📄 Granular Task.md                      ← Dependency-tracked execution tasks (Archive P0–P3; Targets P4–P10)
├── 📄 Current Project Repo Structure Guide.md ← This repository architecture guide
├── 📄 Updates.txt                           ← Source-level gap analysis & 7-tier priority roadmap
├── 📄 gpu_logs.txt                          ← Target 2 live GPU/DRM/eMMC verification log
├── 📄 Nokia_NuraLinux_DeepAnalysis.md       ← Historical root-cause report & resolution log (eMMC/USB/Wi-Fi/init)
├── 📄 DD.md                                 ← Historical display simpledrm handoff diagnosis
├── 📄 dd2.txt                               ← Extended boot/display/reboot debugging notes
├── 📄 Nokia.txt                             ← Porting Q&A, partition/hardware notes
├── 📄 SomeInfoBySeniorDeveloper.txt         ← External developer guidance
├── 📄 photo_6070970207892610322_y.jpg / _23_y.jpg ← Live test screen captures (gitignored)
└── 📄 .gitignore                            ← Excludes `backup/`, `*.img`, `rootfs/`, `*.dtb`, `*.ko`, logs, photos
```

---

## 📂 Folder-by-Folder Explanation

### 📁 `backup/` — Nokia Stock Partition Images

> **The safety net of the entire project.**

- **What:** Full 1.9 GB eMMC backup across 23 raw partition `.img` files plus `sha256sums.txt` (gitignored).
- **Why & When Used:** Restores factory partitions if anything fails (`fastboot flash <partition> backup/<image>.img`), and serves as the ground-truth source for firmware/library extraction:
  - `modem.img` (84 MB), `dsp.img` (16 MB), `persist.img` (28 MB) → WCNSS Wi-Fi/BT, ADSP audio, and NV calibration extraction.
  - `vendor.img` (320 MB) & `system.img` (1.3 GB) → Camera sensor driver identification, audio configs, and `fstab.qcom`.
  - `stock_boot_full.img` (16 MB) → Source of the 19 extracted stock DTBs.

---

### 📁 `dts/` — Working Copy DTS Files

> **Convenient root-level scratchpad kept in strict sync with `linux/` and `lk2nd/`.**

| File | Synced Active Target |
|:---|:---|
| `dts/msm8917-nokia-e2m.dts` | `linux/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dts` |
| `dts/lk2nd-msm8917-nokia-e2m.dts` | `lk2nd/lk2nd/device/dts/msm8952/msm8917-nokia-e2m.dts` |

Edit here, sync with `cp`, then recompile (`make ARCH=arm64 CROSS_COMPILE=aarch64-linux-gnu- qcom/msm8917-nokia-e2m.dtb` or `make TOOLCHAIN_PREFIX=arm-none-eabi- lk2nd-msm8952`).

---

### 📁 `linux/` — Mainline Linux Kernel Source Tree (`7.1.3-msm89x7`)

> **The kernel engine.**

- **Key Paths:**
  - `arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dts` & `Makefile` — Active Nokia E2M DTS (eMMC HS200, microSD, USB peripheral, `mdss`/`dsi0`/`otm1290a` + `pmi8950_wled` lighting, `ft5426`, `pmi8950_smbcharger`/`fg`, `adsp`/`apr`/`wcd_codec`/`aw8738`/`was4761q`, `wcnss`, `&gpu` `gx`/`cx_vfl`, `pm8937` regulators, `&xo_board`, `&sleep_clk` all working).
  - `arch/arm64/boot/dts/qcom/pmi8950.dtsi` — Upstream PMI8950 DTSI included by `msm8917-nokia-e2m.dts`; `pmi8950_smbcharger` (`qcom,pmi8950-smbchg`) and `pmi8950_fg` (`qcom,pmi8996-fg`) bound & verified live on physical **PMI8940** (**Target 1 — Archived**).
  - `arch/arm64/boot/dts/qcom/msm8937-qdsp6.dtsi` — Upstream QDSP6/APR/MI2S audio reference enabled & verified live (**Target 3 — Archived**).
  - `drivers/power/supply/{qcom-smbchg.c,pmi8994_fg.c}` — Mainline charger and fuel-gauge drivers used by **Target 1**.
  - `drivers/gpu/drm/msm/adreno/a3xx_{catalog,gpu}.c` & `adreno_gpu.c` — Freedreno Adreno 308 (`0x03000620`, `a306a` / `revn = 308`) support with `a3xx_irq()` logging & `gx`/`cx_vfl` `PD_FLAG_NO_DEV_LINK` (**Target 2 — Archived**).
  - `drivers/gpu/drm/panel/msm89x7-generated/` — Generated `panel-nokia-e2m-otm1290a.c` (TXD) and `panel-nokia-e2m-otm1290a-hlt.c` (HLT), plus compiled `.ko` and `.ko.zst` modules.
  - `.config` — Active 222 KB `7.1.3-msm89x7` config (identical to `nura-build/rootfs/boot/config`): **already enables** `CONFIG_CHARGER_QCOM_SMBCHG=y`, `CONFIG_BATTERY_PMI8994_FG=y`, `CONFIG_DRM_MSM=m`, `CONFIG_SND_SOC_MSM8916_WCD_ANALOG=m`, `CONFIG_SND_SOC_MSM8916_WCD_DIGITAL=m`, `CONFIG_QCOM_APR=m`, `CONFIG_QCOM_Q6V5_PAS=m`, `CONFIG_VIDEO_QCOM_CAMSS=m`, `CONFIG_WCN36XX=m`, `CONFIG_BT_QCOMSMD=m`. *(Note: `arch/arm64/configs/msm8916_defconfig` lacks the SMBCHG/FG flags, so keep `.config` / `pmos.config` synced if building outside Alpine's packaged kernel).*

---

### 📁 `linux-panel-drivers/` — Panel Driver Generator Workspace

> **Automated MIPI DSI panel driver generator used to produce the Nokia E2M OTM1290A DRM drivers.**

- `config/nokia-e2m.sh` maps both Nokia 2.1 stock panel variants (`otm1290a_720p_video_txd_mp` → `nokia,e2m-otm1290a` and `otm1290a_720p_video_hlt_mp` → `nokia,e2m-otm1290a-hlt`).
- `linux-mdss-dsi-panel-driver-generator/` converts the stock DTB (`dtb/nokia-e2m.dtb`) into mainline `drm_panel` drivers under `out/` and `linux/drivers/gpu/drm/panel/msm89x7-generated/` (active in **Target 2**, archived).

---

### 📁 `lk2nd/` — Secondary Bootloader Source

> **Boot chain bridge running atop Nokia's bootloader.**

- `lk2nd/device/dts/msm8952/msm8917-nokia-e2m.dts` + `rules.mk` handle board ID (`0xA1`), device string matching (`E2M`, `dynamo2`, `Dynamo_00EEA`), OTM1290A TXD/HLT panel detection, GPIO keys, and `lk2nd,pass-simplefb`.
- Compiled output (`lk2nd/build-lk2nd-msm8952/lk2nd.img`, copied to `nura-build/output/lk2nd.img`, 295 KB) is working and tested. Production rebuild without `LK2ND_FORCE_FASTBOOT=1` happens in **Target 7 (Phase 10)**.

---

### 📁 `nura-build/` — Build Workspace & Output Images

> **Staging area where Alpine/postmarketOS packages, kernel, DTB, and modules assemble into flashable images.**

- **`nura-build/output/`:**
  - `lk2nd.img` (295 KB) — Secondary bootloader
  - `boot.img` (32 MB) — Kernel (`7.1.3-msm89x7` `LLVM=-19`) + `initramfs` + `msm8917-nokia-e2m.dtb` + `pmos.stowaway` cmdline (`clk_ignore_unused`, `pd_ignore_unused`, `consoleblank=0`)
  - `nura-rootfs.img` (1.2 GB) — Ext4 rootfs (`LABEL=pmOS_root`)
  - `SHA256SUMS.txt` — Tracked integrity checksums
- **`nura-build/rootfs/`:**
  - Staged Alpine `edge` + postmarketOS `7.1.3-msm89x7` filesystem: `boot/extlinux/extlinux.conf`, `/etc/local.d/unblank.start`, `/etc/profile.d/adreno-quirks.sh` (`GSK_RENDERER=cairo`, `FD_MESA_DEBUG="noblit,inorder"`), `/etc/conf.d/zram-init` (1024 MiB `zstd`), static `usb0` (`172.16.42.1/24`) + `unudhcpd`, `msm-firmware-loader` OpenRC symlinks (unused modem QRTR services disabled), `usr/lib/modules/7.1.3-msm89x7/` (with overlaid `msm.ko.zst` & OTM1290A `.ko.zst`), and `usr/lib/firmware/qcom/` (`a300_pfp.fw`, `a300_pm4.fw`, etc.).

---

### 📁 `stock/` — Decompiled Stock Device Trees & TWRP Reference

> **Ground-truth Qualcomm BSP hardware specifications for Nokia 2.1.**

- `stock/dtbs/msm8917-e2m-mp.dts` (11,231 lines) — Decompiled Mass Production DTS used to resolve every remaining subsystem:
  - **Battery (Target 1):** `qcom,pmic-id = <0x10019 0x20040 0x0 0x0>`, `qcom,qpnp-smbcharger`, `qcom,qpnp-fg`, `FIH HE338COS` (4100 mAh) & `FIH HE341LISHEN` (4000 mAh) battery profiles.
  - **GPU (Target 2):** `qcom,chipid = <0x3000620>` (Adreno 308).
  - **Audio (Target 3):** `msm8x16_wcd` codec, dual `AW87318` speaker PAs (`gpio92`/`93`), `TPA2011D1` (`gpio40`), `WAS4761Q` (`gpio94`), US/EU switch (`gpio63`).
  - **Camera (Target 5):** `qcom,cci@1b0c000`, `sunny_8865` EEPROM, `camera@0`/`1`/`2` MCLKs, GPIOs, and regulators.
- Also holds `00_kernel`, DTBs `01`–`19_*.dtb`, `twrp_device_fih_E2M/`, `twrp_e2m.img` (24 MB), and `twrp_inspect/`.

---

### 📁 `archive/` — Preserved BSP Panel Reference Code

- Preserves original Qualcomm BSP panel files (`lk_panel_otm1290a_720p_video_txd_mp.h`, `panel-otm1290a-txd-mp.c`, `panel-otm1290a-txd-mp.dtsi`, `panel-simple-otm1290a-txd-mp.c`) used as source reference for full DRM/KMS DSI initialization sequences in **Target 2**.

---

### 📁 `Mass Storage Logs/` — Live Diagnostic Log Dump

- Contains captured `PMOS_LOGS` loop dump (`dmesg.txt`, `cmdline.txt`, `blkid.txt`, `partitions.txt`, `fdt.dtb`, `pmOS_init.txt`, `README.txt`, `_info`, `nokia-e2m-edge-7.1.3-msm89x7.tar.gz`).
- Confirms `7.1.3-msm89x7` kernel boot, 63 eMMC `mmcblk0` partitions (`HS200`), `simpledrm` at `0x90001000`, `ft5x06` probe, USB gadget setup, and `No soundcards found`.

---

### 📁 `tools/` — Helper Scripts & Python Environment

- `parse_dtbs.py` — Parses extracted E2M DTBs (`model`, `compatible`, `qcom,msm-id`, `qcom,board-id`, `qcom,pmic-id`).
- `venv/` — Python 3.13 environment with `extract-dtb`, `fdt`, `dtbdump.py`, `fdtmerge.py`, `jsonfdtdump.py`, `pydtc`.

---

## 📄 Root-Level Files Explained

| File | What | Role in Project |
|:---|:---|:---|
| `build-nura-rootfs.sh` | Master rootless builder (`apk.static` + `proot` + `fakeroot`) | Builds `nura-rootfs.img` (`2.2 GB`, `916` pkgs, Phosh+Megapixels+setuid fixes) & `boot.img` (`32 MB`) |
| `Nokia2.1_Partiton_Details.md` | Visual eMMC 63-partition GPT guide & flashing plan | Documents `p50` (`/boot` `ext2`), `p63` (`/` `5.1 GiB`), backups & `p10` reclaim |
| `tether-boot.sh` | Two-stage RAM boot script (`lk2nd.img` → `boot.img`) | Safe testing loop without touching internal storage |
| `poweroff.sh` | Sends `fastboot oem poweroff` via `lk2nd` | Clean shutdown from fastboot mode |
| `README.md` | Project overview, hardware table & build commands | Quick entry point |
| `Memory.md` | Low-token project memory, history log & host migration state | Primary fast-resume entry point for new chats |
| `Implementation Plan.md` | Architecture plan with Archive (P0–P3) & Targets (P4–P10) | High-level roadmap & hardware blueprint |
| `Granular Task.md` | Step-by-step task list with dependency graph | Detailed commands, traps & verification gates |
| `Current Project Repo Structure Guide.md` | Complete repository map & status summary | Documentation of every directory & file |
| `Updates.txt` | Source-level gap analysis (`2026-11-28`) | Defined 7-tier priority roadmap (Targets 1–3 completed) |
| `gpu_logs.txt` | Live Adreno 308 / DRM / eMMC verification capture (`2026-11-28`) | Proves `renderD128` + `gpll0`-safe `mmcblk0` |
| `Nokia_NuraLinux_DeepAnalysis.md` | Historical root-cause analysis & resolution log (`2026-11-26`) | Documents how eMMC, USB SSH, rootfs init & `wcnss` were fixed |
| `DD.md` | Historical display `simpledrm` handoff diagnosis (`2026-11-25`) | Documents pre-Target-2 `simpledrm` handoff fix |
| `dd2.txt` | Extended debug/reboot/netboot notes | Reference for `reboot bootloader` syscall & log inspection |
| `Nokia.txt` | Porting guide & hardware logs | Background reference |
| `SomeInfoBySeniorDeveloper.txt` | External developer notes | Reference best practices |
| `photo_*.jpg` | Device screen capture photos (gitignored) | Visual boot/console captures |
| `.gitignore` | Excludes `backup/`, `*.img`, `rootfs/`, `*.dtb`, `*.ko`, logs, photos | Keeps repo clean and under GitHub file limits |

---

## 🔄 How Everything Connects — Porting Flow

```mermaid
flowchart TD
    A["📁 backup/\n1.9 GB Stock Partitions"] -->|abootimg + extract-dtb + dtc| B["📁 stock/\nmsm8917-e2m-mp.dts\n19 DTBs & TWRP ref"]
    B -->|Hardware specs| C["📁 dts/\nmsm8917-nokia-e2m.dts\nlk2nd DTS (Working Copy)"]
    C -->|Sync| D["📁 linux/arch/arm64/boot/dts/qcom/\nmsm8917-nokia-e2m.dts (ACTIVE)"]
    C -->|Sync| E["📁 lk2nd/device/dts/msm8952/\nmsm8917-nokia-e2m.dts (ACTIVE)"]
    D -->|make dtbs| F["msm8917-nokia-e2m.dtb"]
    G["📁 archive/\nOTM1290A BSP Ref"] --> H["📁 linux-panel-drivers/\nGenerator & Config"]
    H --> I["📁 linux/drivers/gpu/drm/panel/\nmsm89x7-generated/*.ko.zst"]
    F & I & J["build-nura-rootfs.sh"] --> K["📁 nura-build/rootfs/ & output/\nboot.img · nura-rootfs.img"]
    E -->|make lk2nd-msm8952| L["nura-build/output/lk2nd.img ✅"]
    L & K -->|tether-boot.sh| M["Nokia 2.1 (Nura 7.1.3-msm89x7)\n✅ Display+Lighting ✅ Touch ✅ eMMC ✅ USB SSH ✅ Battery\n✅ GPU/DRM ✅ Audio ✅ Wi-Fi/BT/GPS ✅ Camera ✅ Phosh"]
    M -->|Remaining Targets| N["Active Roadmap (P9→P10)\nPM/Clean Rebuild · USB OTG/Flash"]
    N -->|DTS / Driver / Rootfs Fixes| C
```

---

## 🎯 Current Status Summary

| Phase | Target / Subsystem | Status |
|:---|:---|:---|
| **Archive P0–P3** | Setup, Backups, `lk2nd`, `simpledrm` + Touch, eMMC HS200, Rootfs, USB SSH, `wcn36xx` registered | ✅ **Complete & Verified Live (Archived)** |
| **Archive Target 1 (P4)** | **Battery & Charging** (`PMI8940` bound via `pmi8950_smbcharger` + `pmi8950_fg` + `simple-battery`) | ✅ **Verified Live (Archived)** |
| **Archive Target 2 (P5)** | **Adreno 308 GPU, DRM/KMS & Display Lighting** (`msm` + `otm1290a` + `pmi8950_wled`, `renderD128`, `gpll0`/`gpll3`/`gx`/`cx_vfl`, QRTR & `adreno-quirks.sh` fixes) | ✅ **Verified Live (Archived)** |
| **Archive Target 3 (P6)** | **Audio** (`ADSP`, `APR`, `WCD`, `AW8738`, `WAS4761Q`, UCM2 verified live; persist into `build-nura-rootfs.sh` in P9.3) | ✅ **Verified Live (Archived)** |
| **Archive Target 4 (P7)** | **Wi-Fi, Bluetooth & GPS/Location** (`wcn36xx` `wlan0`, `btqcomsmd`, GPS/location verified live via tether-boot; persist into `build-nura-rootfs.sh` in P9.3) | ✅ **Verified Live (Archived)** |
| **Archive Target 5 (P8)** | **Camera Subsystem** (`cci` + `camss` + `s5k4h7` `0x487b` rear & `gc5025` `0x5025` front; live RAW10 capture verified) | ✅ **Verified Live (Archived)** |
| **Target 6 (P9)** | **Power Management & Clean Rebuild** (`clk/pd_ignore_unused` removed, `s2idle` verified, `916`-pkg clean rebuild + `unix_chkpwd` unlock fix live on eMMC; `cx_vfl` drain check optional) | ✅ **Verified Live (P9.1–P9.4)** |
| **Target 7 (P10)** | **Standalone Internal eMMC Boot Live** (`p7` `lk2nd.img` + `p50` `ext2` `/boot` + `p63` `5.1G` `/`, zero SD card needed; `P10.1` USB OTG extcon optional) | ✅ **Standalone Boot Live (USB OTG Optional)** |
