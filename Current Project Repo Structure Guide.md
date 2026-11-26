# 📁 Current Project Repo Structure Guide
## Nokia 2.1 (E2M) — Nura Linux Porting Project

> **Device:** Nokia 2.1 (E2M / Dynamo2) · SoC: Qualcomm MSM8917 · 1 GB RAM · 8 GB eMMC  
> **Goal:** Run mainline Linux (Nura / PostmarketOS) on Nokia 2.1 natively  
> **Last Updated:** 2026-11-26

---

## 🗺️ Repository Map

```
/home/Shaba/Projects/Nokia/
│
├── 📁 archive/                        ← Preserved reference panel code (DO NOT DELETE)
│   └── panels/
│       └── otm1290a_720p_video_txd_mp/
│           ├── lk_panel_otm1290a_720p_video_txd_mp.h
│           ├── panel-otm1290a-txd-mp.c
│           ├── panel-otm1290a-txd-mp.dtsi
│           └── panel-simple-otm1290a-txd-mp.c
│
├── 📁 backup/                         ← Full Nokia 2.1 stock partition images (1.9 GB total)
│   ├── aboot.img                      ← Stock Android bootloader
│   ├── boot.img                       ← Stock Android kernel + ramdisk
│   ├── stock_boot_full.img            ← Full stock boot (with all DTBs embedded)
│   ├── system.img     (1.3 GB)        ← Stock Android 10 system partition
│   ├── vendor.img     (320 MB)        ← Stock Android vendor partition
│   ├── modem.img      (84 MB)         ← Qualcomm modem firmware (AMSS)
│   ├── persist.img    (28 MB)         ← PMIC/NV calibration data
│   ├── recovery.img   (24 MB)         ← Stock recovery image
│   ├── dsp.img        (16 MB)         ← Digital signal processor firmware
│   ├── splash.img      (4 MB)         ← Boot splash screen image
│   ├── tz.img          (2 MB)         ← Qualcomm TrustZone (ARM TF-A)
│   ├── fsg.img         (1.5 MB)       ← Factory firmware store
│   ├── modemst1/2.img  (1.5 MB each)  ← Modem NV storage
│   ├── cmnlib.img / cmnlib64.img      ← QSEE common library
│   ├── keymaster.img   (1 MB)         ← Keymaster TEE app
│   ├── lk2nd_part.img  (512 KB)       ← Stock lk2nd partition snapshot
│   ├── rpm.img         (512 KB)       ← Resource Power Manager firmware
│   ├── sbl1.img        (512 KB)       ← Secondary boot loader stage 1
│   ├── devcfg.img      (256 KB)       ← Qualcomm device hardware config
│   ├── fsc.img           (1 KB)       ← Filesystem credentials
│   └── sha256sums.txt                 ← Integrity checksums for all images
│
├── 📁 dts/                            ← Working copies of YOUR custom DTS files
│   ├── msm8917-nokia-e2m.dts          ← Mainline kernel DTS (working draft)
│   └── lk2nd-msm8917-nokia-e2m.dts   ← lk2nd secondary bootloader DTS
│
├── 📁 linux/                          ← Full mainline Linux kernel source tree
│   ├── arch/
│   │   ├── arm64/
│   │   │   ├── boot/dts/qcom/
│   │   │   │   ├── msm8917-nokia-e2m.dts   ← YOUR Nokia 2.1 kernel DTS (ACTIVE)
│   │   │   │   ├── msm8917-nokia-e2m.dtb   ← Compiled DTB (built output)
│   │   │   │   ├── msm8917.dtsi             ← MSM8917 SoC base (upstream, don't edit)
│   │   │   │   ├── pm8937.dtsi              ← PM8937 PMIC base (upstream)
│   │   │   │   └── pmi8950.dtsi             ← PMI8950/8940 PMIC base (upstream)
│   │   │   └── configs/
│   │   │       ├── defconfig                ← ARM64 generic defconfig
│   │   │       └── msm8916_defconfig        ← Qualcomm MSM89xx specific config
│   └── drivers/gpu/drm/panel/
│       ├── msm89x7-generated/               ← Nokia E2M display panel drivers
│       │   ├── panel-nokia-e2m-otm1290a.c   ← OTM1290A panel (TXD variant) driver
│       │   ├── panel-nokia-e2m-otm1290a-hlt.c ← OTM1290A panel (HLT variant) driver
│       │   ├── panel-nokia-e2m-otm1290a-hlt.ko ← Compiled kernel module
│       │   └── [other msm89x7 device panels]
│       └── msm8916-generated/               ← MSM8916 device panel drivers (reference)
│
├── 📁 lk2nd/                          ← Little Kernel 2nd (secondary bootloader) source
│   ├── lk2nd/device/dts/msm8952/
│   │   └── msm8917-nokia-e2m.dts      ← Nokia E2M lk2nd board DTS (ACTIVE)
│   ├── app/aboot/                     ← Android boot / fastboot application
│   └── arch/arm/                      ← ARM architecture support
│
├── 📁 nura-build/                     ← Build workspace — all built artifacts
│   ├── output/                        ← FINAL flashable images
│   │   ├── boot.img      (32 MB)      ← Nura Linux boot image (kernel + initramfs + DTB)
│   │   ├── lk2nd.img     (295 KB)     ← Compiled lk2nd secondary bootloader
│   │   ├── nura-rootfs.img (1.2 GB)   ← Nura Linux ext4 root filesystem
│   │   └── SHA256SUMS.txt             ← Checksums for all output images
│   └── rootfs/                        ← Staged Nura Linux root filesystem tree
│       ├── boot/
│       │   ├── vmlinuz                ← PostmarketOS mainline kernel binary
│       │   ├── initramfs              ← Initial RAM filesystem
│       │   ├── msm8917-nokia-e2m.dtb  ← Nokia E2M compiled DTB (from linux/)
│       │   ├── dtbs/qcom/             ← All Qualcomm DTBs from kernel package
│       │   └── extlinux/
│       │       └── extlinux.conf      ← Boot menu config (kernel cmdline lives here)
│       ├── bin/ sbin/ usr/ lib/ etc/  ← Alpine/PostmarketOS userspace
│       └── home/ root/ dev/ proc/ sys/
│
├── 📁 stock/                          ← Decompiled Nokia stock DTS + original DTBs
│   ├── dtbs/
│   │   ├── 00_kernel                  ← Raw kernel blob (zImage+dtb) from stock boot
│   │   ├── 10_..._E2M_EVT1.dtb       ← E2M Engineering Verification Test 1 DTB
│   │   ├── 11_..._E2M_EVT2.dtb       ← E2M Engineering Verification Test 2 DTB
│   │   ├── 12_..._E2M_DVT1.dtb       ← E2M Design Verification Test 1 DTB
│   │   ├── 13_..._E2M_DVT2.dtb       ← E2M Design Verification Test 2 DTB
│   │   ├── 14_..._E2M_PVT.dtb        ← E2M Production Verification Test DTB
│   │   ├── 15_..._E2M_MP.dtb         ← E2M Mass Production DTB (THE KEY ONE)
│   │   └── msm8917-e2m-mp.dts        ← Decompiled Mass Production DTS (reference)
│   └── twrp_device_fih_E2M/          ← TWRP device tree reference files
│
├── 📁 tools/                          ← Helper scripts for DTB analysis
│   └── [dtb extraction / parse scripts]
│
├── 📁 archive/                        ← Panel driver reference code (preserved)
│
├── 📄 build-nura-rootfs.sh            ← Master rootfs build script (apk+proot)
├── 📄 tether-boot.sh                  ← Two-stage RAM tether-boot automation
├── 📄 poweroff.sh                     ← Safe power-off via lk2nd fastboot
├── 📄 README.md                       ← Project overview and build instructions
├── 📄 Implementation Plan.md          ← Full porting architecture plan
├── 📄 Granular Task.md                ← Task list with dependency graph
├── 📄 DD.md                           ← Display debug journal
├── 📄 Nokia_NuraLinux_DeepAnalysis.md ← SDHCI/eMMC error analysis report
├── 📄 Nokia.txt                       ← Hardware logs, partition maps, fastboot info
├── 📄 SomeInfoBySeniorDeveloper.txt   ← Developer notes and guidance
├── 📄 dd2.txt                         ← Extended debug/research notes
└── 📄 .gitignore                      ← Git exclusions (backup/, *.img, rootfs/, etc.)
```

---

## 📂 Folder-by-Folder Explanation

---

### 📁 `backup/` — Nokia Stock Partition Images

> **The safety net of the entire project.**

#### ❓ What is it?
A complete snapshot of every partition on the Nokia 2.1's eMMC flash memory, taken before any modifications were made. Contains 1.9 GB of original Nokia firmware across 24 image files.

#### 🤔 Why does it exist?
If anything goes wrong during porting — a bad flash, a corrupted partition, a bricked bootloader — these images are used to restore the phone to factory state using `fastboot flash <partition> backup/<image>.img`. **Without this, a failed flash = a permanently bricked device.**

#### ⏰ When is it used?
- **Recovery:** When a partition gets corrupted during experimentation
- **Reference:** To extract device information (hardware IDs, cmdline, DTBs) hidden inside `stock_boot_full.img` and `system.img`
- **Firmware extraction:** `modem.img`, `dsp.img`, `persist.img` contain firmware blobs needed for WiFi, Bluetooth, and audio in Nura Linux
- **Partition verification:** Mount `system.img` to read `fstab.qcom` and confirm the correct `root=/dev/mmcblkXpY` number

#### 🔧 How is it used?
```bash
# Restore a single partition (e.g., boot)
fastboot flash boot backup/boot.img

# Extract Nokia E2M DTBs for DTS reference
abootimg -x backup/stock_boot_full.img
python3 -m extract_dtb zImage -o stock_dtbs/

# Mount system.img to find correct partition numbers
sudo mount -o ro,loop backup/system.img /tmp/sys
cat /tmp/sys/vendor/etc/fstab.qcom
sudo umount /tmp/sys
```

#### 🎯 Role in Porting
Provides the **ground truth** for all hardware-specific configuration. Everything in the custom DTS files was originally derived by reading the decompiled Nokia stock DTBs that live inside `stock_boot_full.img`.

---

### 📁 `dts/` — Working Copy DTS Files

> **Your scratchpad — the place you edit before promoting changes.**

#### ❓ What is it?
Two Device Tree Source files maintained as a convenient working copy at the project root level, separate from the deep kernel tree path.

| File | Purpose |
|:---|:---|
| `msm8917-nokia-e2m.dts` | Mainline kernel board DTS for Nokia 2.1 |
| `lk2nd-msm8917-nokia-e2m.dts` | lk2nd secondary bootloader board DTS |

#### 🤔 Why does it exist?
Editing files buried 7 directories deep in `linux/arch/arm64/boot/dts/qcom/` is inconvenient. These copies live at the root so you can open, compare, and patch them quickly. After editing, the changes are synced/copied into the kernel tree and lk2nd tree.

#### ⏰ When is it used?
- When making DTS changes for new hardware support (eMMC, audio, WiFi nodes)
- When comparing the current DTS against the stock `msm8917-e2m-mp.dts` reference
- When reviewing what peripheral nodes are present vs missing

#### 🔧 How is it used?
```bash
# Edit the working copy
nano dts/msm8917-nokia-e2m.dts

# Sync changes to kernel tree
cp dts/msm8917-nokia-e2m.dts linux/arch/arm64/boot/dts/qcom/

# Then recompile the DTB
cd linux && make ARCH=arm64 CROSS_COMPILE=aarch64-linux-gnu- dtbs
```

#### 🎯 Role in Porting
Acts as the **single source of truth** for all Nokia 2.1 hardware description. Every peripheral that works (or doesn't) in Nura Linux is defined here — display, touch, storage, USB, regulators, GPIO keys.

---

### 📁 `linux/` — Mainline Linux Kernel Source Tree

> **The engine. The largest component (~GB). The kernel that actually runs on the phone.**

#### ❓ What is it?
A full clone of the **postmarketOS msm89x7-mainline Linux kernel** — a fork of mainline Linux specifically tuned for Qualcomm MSM8916/MSM8917/MSM8953 devices. Contains the full kernel source including architecture code, drivers, and device tree infrastructure.

**Key sub-paths for this project:**

| Path | Contents |
|:---|:---|
| `linux/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dts` | **YOUR Nokia 2.1 DTS** (the active one) |
| `linux/arch/arm64/boot/dts/qcom/msm8917.dtsi` | MSM8917 SoC base — defines all hardware blocks (eMMC, USB, GPU, etc.) |
| `linux/arch/arm64/boot/dts/qcom/pm8937.dtsi` | PM8937 PMIC — defines all voltage regulators |
| `linux/arch/arm64/boot/dts/qcom/pmi8950.dtsi` | PMI8940 PMIC — defines backlight, charger |
| `linux/arch/arm64/configs/msm8916_defconfig` | Kernel config — what drivers get compiled in |
| `linux/drivers/gpu/drm/panel/msm89x7-generated/` | Nokia E2M custom display panel drivers |

#### 🤔 Why does it exist?
Nokia 2.1 runs on Qualcomm's MSM8917 chip. For Linux to boot and talk to all hardware on this chip, it needs a kernel with the right drivers compiled in. The stock Nokia kernel is a heavily-patched Android kernel that **cannot** be used for mainline Linux. This msm89x7-mainline kernel has had all the necessary Qualcomm drivers upstreamed and working.

#### ⏰ When is it used?
- **At build time:** To compile the kernel binary (`vmlinuz`) and Device Tree Blob (`msm8917-nokia-e2m.dtb`) that go into `boot.img`
- **When adding hardware support:** New peripherals (audio codec, WiFi chip) require adding their driver nodes to the DTS
- **When debugging:** `dmesg` output from the running kernel is compared against driver source code here to find bugs

#### 🔧 How is it used?
```bash
cd linux

# Configure the kernel
make ARCH=arm64 CROSS_COMPILE=aarch64-linux-gnu- msm8916_defconfig

# Compile only the Device Tree Blob (fast)
make ARCH=arm64 CROSS_COMPILE=aarch64-linux-gnu- dtbs

# Full kernel build (slow — 30-60 min)
make ARCH=arm64 CROSS_COMPILE=aarch64-linux-gnu- -j$(nproc) Image.gz dtbs modules

# Output locations:
# → arch/arm64/boot/Image.gz     (kernel)
# → arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dtb  (device tree)
```

#### 🎯 Role in Porting
**Everything that works on the phone is controlled from here.** Display, touch, eMMC storage, USB networking, GPU — all depend on the DTS and driver configuration inside this tree. The current eMMC failure (TCXO clock error) is rooted in `msm8917-nokia-e2m.dts` inside this folder.

---

### 📁 `linux/drivers/gpu/drm/panel/msm89x7-generated/` — Nokia Display Panel Drivers

> **The display brain — tells the kernel how to talk to the OTM1290A LCD controller.**

#### ❓ What is it?
Auto-generated C source drivers for the Nokia 2.1's display panel — the **Truly OTM1290A** (720×1280, MIPI DSI video mode). Two variants:
- `panel-nokia-e2m-otm1290a.c` — TXD manufacturer variant
- `panel-nokia-e2m-otm1290a-hlt.c` — HLT manufacturer variant (also compiled to `.ko`)

#### 🤔 Why does it exist?
The OTM1290A panel is not upstream in mainline Linux. These drivers were **generated from the Nokia stock kernel** (which had a Qualcomm BSP panel driver in `dsi_panel.c`). The generator translates the proprietary Qualcomm DSI sequence format into standard Linux DRM panel driver format.

#### ⏰ When is it used?
Currently these drivers are **not yet active** because `mdss` and `mdss_dsi0` are set to `status = "disabled"` in the DTS (intentionally, to allow `simpledrm` to work for now). They become relevant when transitioning from `simpledrm` (basic framebuffer) to full DRM/KMS display (proper kernel display management with rotation, power management, brightness).

#### 🔧 How is it used?
```bash
# Load the panel module after booting
insmod panel-nokia-e2m-otm1290a-hlt.ko

# Or enable in DTS by setting mdss status = "okay"
# and re-compiling + flashing
```

#### 🎯 Role in Porting
**Future phase:** Required for proper display power management, brightness control, and display rotation. The current working display uses `simpledrm` (a simple memory-mapped framebuffer that just reads from what lk2nd set up). These drivers will replace that with full DRM/KMS when eMMC is working and the system is stable.

---

### 📁 `lk2nd/` — Secondary Bootloader Source

> **The key that unlocks mainline Linux on a locked-down Nokia boot chain.**

#### ❓ What is it?
Source code for **lk2nd** ("Little Kernel 2nd") — an open-source secondary bootloader. On Nokia 2.1, the stock Qualcomm bootloader cannot be replaced. lk2nd sits inside the `boot` partition, **runs on top of** Nokia's bootloader, and provides:
- Device identification (matches the Nokia 2.1 by board-id `0xA1`)
- Panel detection (detects which OTM1290A variant is installed)
- A proper Fastboot interface for safely flashing images
- `lk2nd.pass-simplefb` — passes the display framebuffer address to Linux so `simpledrm` works
- Loading the mainline kernel with the correct Device Tree

**The Nokia E2M board DTS lives at:**
`lk2nd/lk2nd/device/dts/msm8952/msm8917-nokia-e2m.dts`

#### 🤔 Why does it exist?
Nokia's stock bootloader is locked. It only boots signed Android kernels. Without lk2nd, you cannot boot any custom Linux — the stock bootloader would reject it. lk2nd runs as a "chainloaded" bootloader: Nokia's bootloader thinks it's loading an Android kernel, but actually launches lk2nd, which then loads mainline Linux.

#### ⏰ When is it used?
- **During development:** `fastboot boot lk2nd.img` loads lk2nd into RAM (safe, no flash needed)
- **When deployed:** `fastboot flash boot lk2nd.img` permanently installs it to the boot partition
- **Every single boot:** lk2nd runs every time the phone powers on (when permanently flashed)

#### 🔧 How is it used?
```bash
cd lk2nd

# Build lk2nd for MSM8952 (covers MSM8917 too)
make TOOLCHAIN_PREFIX=arm-none-eabi- lk2nd-msm8952 -j$(nproc)

# Output: build-lk2nd-msm8952/lk2nd.img

# Test-boot without flashing (RAM-only, safe)
fastboot boot nura-build/output/lk2nd.img

# Permanently flash to boot partition
fastboot flash boot nura-build/output/lk2nd.img
```

#### 🎯 Role in Porting
**Foundational — without lk2nd, nothing else works.** It's already successfully built and working (`lk2nd.img` = 295 KB). It correctly identifies the Nokia 2.1, detects the OTM1290A panel variant, hands off the framebuffer address to Linux, and boots `boot.img`. ✅ **This phase is complete.**

---

### 📁 `nura-build/` — Build Workspace and Output

> **The assembly line — where all pieces come together into flashable images.**

#### ❓ What is it?
The build workspace containing two sub-areas:

**`nura-build/output/`** — Final deliverable images ready to flash:
| File | Size | Description |
|:---|:---|:---|
| `lk2nd.img` | 295 KB | Compiled secondary bootloader |
| `boot.img` | 32 MB | Kernel + initramfs + cmdline (what goes in `boot` partition) |
| `nura-rootfs.img` | 1.2 GB | Nura Linux root filesystem (ext4, label `pmOS_root`) |

**`nura-build/rootfs/`** — Staged root filesystem tree (what becomes `nura-rootfs.img`):
- Alpine Linux base packages + PostmarketOS packages
- `boot/vmlinuz` — the kernel binary
- `boot/initramfs` — initial RAM disk
- `boot/msm8917-nokia-e2m.dtb` — Nokia E2M device tree
- `boot/extlinux/extlinux.conf` — boot menu with kernel cmdline
- Full Linux userspace (busybox, OpenRC, udev, SSH, zram-init...)

#### 🤔 Why does it exist?
The porting process requires combining many components (kernel, dtb, rootfs, panel drivers) into flashable images. This folder is the staging area where everything assembles before flashing to the phone. Having a separate build directory keeps the source trees (linux/, lk2nd/) clean.

#### ⏰ When is it used?
- After every DTS or kernel config change: re-run `build-nura-rootfs.sh` to regenerate
- When testing: images from `output/` are flashed or tether-booted via `tether-boot.sh`
- The `extlinux.conf` inside here is what actually controls what cmdline the kernel gets at boot

#### 🔧 How is it used?
```bash
# Build everything (takes 15-30 min, requires root or proot)
./build-nura-rootfs.sh

# View what's in the output
ls -lah nura-build/output/

# Check the boot cmdline
cat nura-build/rootfs/boot/extlinux/extlinux.conf

# Flash the rootfs to system partition (from lk2nd fastboot)
fastboot flash system nura-build/output/nura-rootfs.img

# Or tether-boot (RAM-only, safe)
./tether-boot.sh
```

#### 🎯 Role in Porting
**The final packaging stage.** The working `boot.img` and `lk2nd.img` here have already achieved display and touch. The `nura-rootfs.img` is built and deployed — the current goal is getting `mmcblk0` (eMMC) to initialize so the rootfs mounts and normal boot proceeds.

---

### 📁 `stock/` — Decompiled Nokia Stock Device Trees

> **The hardware blueprint — the original Nokia engineer's work, decompiled for reference.**

#### ❓ What is it?
19 original Nokia DTBs extracted from `backup/stock_boot_full.img`, plus the decompiled Mass Production DTS (`msm8917-e2m-mp.dts`) — the most important hardware reference file in the entire project. Also contains TWRP device tree reference files.

**The 19 DTBs represent different hardware revisions:**
- `10–11` → E2M EVT1/EVT2 (Engineering Verification Test — early prototypes)
- `12–13` → E2M DVT1/DVT2 (Design Verification Test — pre-production)
- `14` → E2M PVT (Production Verification Test)
- `15` → **E2M MP (Mass Production) ← This is what your phone has**
- `16–19` → MSM8952 MTP/CDP/QRD reference boards (not Nokia)

#### 🤔 Why does it exist?
The stock Nokia engineers encoded **every hardware detail** of the Nokia 2.1 in these DTBs — GPIO numbers, I2C addresses, regulator voltages, SDHCI tuning parameters, clock frequencies, pinctrl drive strengths. The mainline `msm8917.dtsi` only has the generic MSM8917 SoC framework. Nokia-specific pin assignments and tuning **only exist** in these stock DTBs.

#### ⏰ When is it used?
- **Always, as reference:** When a peripheral doesn't work in mainline, compare the failing DTS node against the equivalent node in `stock/dtbs/msm8917-e2m-mp.dts`
- **For the SDHCI fix:** The eMMC tuning values (drive strength, DLL phase) in the stock DTS are needed to fix the current `TCXO clk not present` error
- **For future audio/WiFi work:** Audio codec initialization sequences, Bluetooth pinctrl, WiFi chip power sequences are all in here

#### 🔧 How is it used?
```bash
# Directly read the MP DTS (most useful)
cat stock/dtbs/msm8917-e2m-mp.dts | grep -A 30 "sdhc_1"

# Compare stock SDHCI config vs your current config
diff <(grep -A 20 "sdhc_1" stock/dtbs/msm8917-e2m-mp.dts) \
     <(grep -A 20 "sdhc_1" dts/msm8917-nokia-e2m.dts)

# Check audio nodes
grep -A 50 "wcd9" stock/dtbs/msm8917-e2m-mp.dts
```

#### 🎯 Role in Porting
**The most critical reference resource.** When a driver fails to probe in mainline Linux, the answer is almost always in `msm8917-e2m-mp.dts`. The current eMMC issue can be directly debugged by comparing the `sdhc_1` node here against the mainline DTS.

---

### 📁 `archive/` — Preserved Panel Reference Code

> **Historical record — the original Qualcomm BSP panel code for the OTM1290A.**

#### ❓ What is it?
Preserved copies of the Nokia 2.1's original Qualcomm BSP (Board Support Package) panel driver files for the **OTM1290A TXD MP variant**:
- `lk_panel_otm1290a_720p_video_txd_mp.h` — LK bootloader panel header
- `panel-otm1290a-txd-mp.c` — Qualcomm BSP DRM panel driver (Android format)
- `panel-otm1290a-txd-mp.dtsi` — Qualcomm BSP panel device tree include
- `panel-simple-otm1290a-txd-mp.c` — Simplified panel driver attempt

#### 🤔 Why does it exist?
These are the **source material** from which the mainline-compatible panel drivers in `linux/drivers/gpu/drm/panel/msm89x7-generated/` were generated. They're archived (not deleted) because they contain the DSI initialization sequence — the exact sequence of commands sent to the OTM1290A LCD controller to wake it up. This is not documented anywhere else.

#### ⏰ When is it used?
- When debugging display issues that go beyond `simpledrm`
- When writing a proper DRM panel driver (future phase)
- When verifying that the generated panel driver matches the original initialization sequence

#### 🔧 How is it used?
```bash
# View the DSI init sequence (panel-specific commands)
cat archive/panels/otm1290a_720p_video_txd_mp/panel-otm1290a-txd-mp.c | grep -A 5 "dsi_panel_cmd"

# Compare against generated mainline driver
diff archive/panels/otm1290a_720p_video_txd_mp/panel-otm1290a-txd-mp.c \
     linux/drivers/gpu/drm/panel/msm89x7-generated/panel-nokia-e2m-otm1290a.c
```

#### 🎯 Role in Porting
Reference archive for display hardware bring-up. Not used in daily development but essential when enabling full DRM/KMS display support in a future phase.

---

### 📁 `tools/` — Helper Scripts

> **The toolbox for reverse-engineering Nokia's stock firmware.**

#### ❓ What is it?
Helper scripts and utilities for DTB extraction, decompilation, and analysis. Assists in translating Nokia's stock firmware into information usable for mainline porting.

#### 🤔 Why does it exist?
Extracting DTBs from boot images, decompiling them, and parsing hardware IDs involves multiple tools chained together. These scripts automate that pipeline so you don't have to remember every command.

#### ⏰ When is it used?
- When extracting new DTBs from the backup images
- When comparing stock DTS nodes against mainline DTS nodes
- When searching for undocumented hardware details (clock frequencies, register addresses)

#### 🔧 How is it used?
```bash
# Example: Extract and decompile all DTBs from stock boot
python3 tools/parse_dtbs.py backup/stock_boot_full.img

# Or manually using the pipeline:
abootimg -x backup/stock_boot_full.img
python3 -m extract_dtb zImage -o stock_dtbs/
for f in stock_dtbs/*.dtb; do dtc -I dtb -O dts -o "${f%.dtb}.dts" "$f"; done
```

#### 🎯 Role in Porting
Utility support role. Critical during the initial hardware research phase (now complete), and again whenever a new peripheral needs reverse-engineering.

---

## 📄 Root-Level Files Explained

| File | What | Why | When Used |
|:---|:---|:---|:---|
| `build-nura-rootfs.sh` | Master build script — bootstraps full Nura rootfs using `apk.static` + `proot` | Automates the entire rootfs creation from scratch (packages, config, DTB, ext4 image) | Run after any change to DTS, kernel config, or rootfs package list |
| `tether-boot.sh` | Two-stage RAM boot automation — boots lk2nd then Nura Linux, all in RAM | Allows safe testing without flashing — phone returns to Android on power cycle | Every test cycle during development |
| `poweroff.sh` | Sends `fastboot oem poweroff` via lk2nd | Nokia 2.1 has no software poweroff in fastboot mode; this workaround boots lk2nd and sends the poweroff command | When you need to power off the phone cleanly during fastboot sessions |
| `README.md` | Project overview, device specs, build instructions | Entry point for the project — quick reference for build commands | First thing to read; kept updated |
| `Implementation Plan.md` | Full porting architecture — phase-by-phase plan from hardware extraction to daily-driver | Documents the overall strategy; each phase's goal, files involved, verification steps | Planning and tracking progress |
| `Granular Task.md` | Detailed task list with dependency graph (P0.1 → P6.7) | Tracks every individual step with interdependencies — prevents out-of-order execution that causes hard-to-debug failures | Daily task tracking |
| `DD.md` | Display debug journal — documents the blank screen problem and solution | Chronicles the display bring-up process with the exact fixes applied | Reference when display issues recur |
| `Nokia_NuraLinux_DeepAnalysis.md` | Deep analysis report — eMMC errors, DTS origin, all bugs with solutions | Comprehensive reference for the current eMMC blocker | Current phase debugging |
| `Nokia.txt` | Raw hardware logs — partition mappings, fastboot vars, kernel cmdlines | Ground truth hardware data extracted from the actual phone | When verifying any hardware detail |
| `SomeInfoBySeniorDeveloper.txt` | External developer guidance and notes | Context from someone experienced with MSM89x7 porting | Reference for best practices |
| `.gitignore` | Excludes `backup/`, `*.img`, `rootfs/`, build artifacts | Prevents 2+ GB of binary images from being committed to git | Automatic — maintained by git |

---

## 🔄 How Everything Connects — Porting Flow

```mermaid
flowchart TD
    A["📁 backup/\nstock_boot_full.img\nSystem.img, vendor.img"] -->|abootimg + extract-dtb + dtc| B
    B["📁 stock/\nmsm8917-e2m-mp.dts\n19 E2M DTBs"] -->|Hardware reference| C
    C["📁 dts/\nmsm8917-nokia-e2m.dts\nlk2nd DTS\nWorking copy"] -->|Sync| D
    C -->|Sync| E
    D["📁 linux/arch/arm64/boot/dts/qcom/\nmsm8917-nokia-e2m.dts\nACTIVE kernel DTS"] -->|make dtbs| F
    E["📁 lk2nd/device/dts/msm8952/\nmsm8917-nokia-e2m.dts\nACTIVE lk2nd DTS"] -->|make lk2nd-msm8952| G
    F["msm8917-nokia-e2m.dtb\nCompiled Device Tree"] -->|Packaged into| H
    G["nura-build/output/lk2nd.img\n✅ Working"] -->|fastboot boot Stage 1| I
    H["nura-build/output/boot.img\nKernel + DTB + initramfs"] -->|fastboot boot Stage 2| I
    J["📁 archive/\nOTM1290A panel code"] -->|Reference for| K
    K["📁 linux/drivers/drm/panel/msm89x7-generated/\nNokia E2M panel drivers"] -->|Built into| H
    I["Nokia 2.1\nRunning Nura Linux\n✅ Display ✅ Touch ❌ eMMC"] -->|dmesg + ssh| L
    L["Debug & Fix\nDTS + cmdline updates"] -->|Loop back to fix| C
    M["📁 nura-build/rootfs/\nStaged rootfs tree"] -->|mkfs.ext4| N
    N["nura-build/output/nura-rootfs.img\n1.2 GB ext4"] -->|fastboot flash system| I
    O["build-nura-rootfs.sh"] -->|Builds| M
    P["tether-boot.sh"] -->|Automates| I
```

---

## 🎯 Current Status Summary

| Phase | Folder(s) Involved | Status |
|:---|:---|:---|
| **Phase 0 — Setup & Hardware Research** | `backup/`, `stock/`, `tools/` | ✅ Complete |
| **Phase 1 — lk2nd Secondary Bootloader** | `lk2nd/`, `dts/lk2nd-*.dts`, `nura-build/output/lk2nd.img` | ✅ Complete |
| **Phase 2 — Kernel DTS + Display (simpledrm)** | `linux/`, `dts/`, `nura-build/output/boot.img` | ✅ Complete |
| **Phase 3 — Root Filesystem + Boot** | `nura-build/`, `build-nura-rootfs.sh`, `tether-boot.sh` | ✅ Complete (SD rootfs + OpenRC + SSH) |
| **Phase 4 — Internal Storage (eMMC)** | `dts/msm8917-nokia-e2m.dts` → `sdhc_1`, `&xo_board`, `&sleep_clk` | ✅ Complete (`mmcblk0` HS200 working) |
| **Phase 5 — Full DRM Display + GPU** | `linux/drivers/drm/panel/msm89x7-generated/`, `archive/` | ⏳ Future (`simpledrm` active) |
| **Phase 6 — WiFi / BT / Audio** | `backup/modem.img`, `backup/persist.img`, `wcnss`, `msm-firmware-loader` | ⚠️ WiFi/BT `wlan0` working · Audio pending |

> [!NOTE]
> `xo_board` (19.2 MHz), `sleep_clk` (32.768 kHz), `sdhc_1` (HS200 eMMC), `usb0` (`ci_hdrc.0` + SSH), `wcnss` (`wlan0` + BT), `/sbin/init`, and `consoleblank=0` are all fixed and verified live on Nokia 2.1.
