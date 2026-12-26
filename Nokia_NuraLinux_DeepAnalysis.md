# 📱 Nokia 2.1 (E2M) — Nura Linux: Deep Analysis Report

> **Historical Snapshot (`2026-11-26`):** This report documents the Archive Phase 3 resolution of eMMC, USB SSH, rootfs init, and `wcnss` registration. Subsequent milestones (**Target 1 Battery**, **Target 2 Adreno 308 GPU + full `msm` KMS**, and **Target 3 Audio**) are recorded in [Memory.md](./Memory.md) and [Implementation Plan.md](./Implementation%20Plan.md).  
> **Device:** Nokia 2.1 (E2M / Dynamo2) · SoC: Qualcomm MSM8917 (Snapdragon 425) · 1 GB RAM · 8 GB eMMC  
> **Target OS:** Nura Linux (PostmarketOS + Mainline Linux, msm89x7 kernel)  
> **Status:** lk2nd ✅ · Display ✅ · Touch ✅ · **eMMC ✅ · USB SSH ✅ · WiFi/BT ✅**  
> **Updated:** 2026-11-26 (All Critical & Boot Blockers Fixed and Verified Live)

---

## 1. What You Have Built — Git + Codebase Summary

### Git Timeline

| Commit | Date | What Was Done |
|:---|:---|:---|
| `00eed2a7` | 2026-11-24 | Initial commit — Nokia 2.1 lk2nd board DTS, mainline kernel DTS, rootfs build script |
| `7f9bfef4` | 2026-11-25 | Display fix — splash framebuffer clocks, `cont_splash_mem`, `clk_ignore_unused pd_ignore_unused`, tether-boot runner |

### Confirmed Working Components

| Component | File / Output | Status |
|:---|:---|:---|
| **lk2nd.img** (Secondary bootloader) | `nura-build/output/lk2nd.img` (295 KB) | ✅ Working |
| **lk2nd DTS** | `dts/lk2nd-msm8917-nokia-e2m.dts` + `lk2nd/device/dts/msm8952/` | ✅ Correct panel matching & pass-simplefb |
| **boot.img** (Nura Linux kernel) | `nura-build/output/boot.img` (32 MB) | ✅ Booting |
| **Display (simpledrm)** | framebuffer @ `0x90001000`, 720×1280 r8g8b8, MDSS clocks pinned | ✅ Working after last commit |
| **Touch** (FT5426) | `blsp1_i2c3`, IRQ gpio65, reset gpio64 | ✅ Working |
| **Nura rootfs** | `nura-build/output/nura-rootfs.img` (1.2 GB ext4) | Built, deployed to `mmcblk0p27` |

---

## 2. The Current Blocker — Internal Storage (eMMC) Failure

### What the Screen Shows (from your photo)

```
sdhci_msm 7824900.mmc: TCXO clk not present (-517)
sdhci_msm 7824900.mmc: Got CD GPIO
sdhci_msm 7824900.mmc: TCXO clk not present (-517)
...  (many repeats — 6-8 retries)
mmc0: SDHCI controller on 7824900.mmc [7824900.mmc] using ADMA 64-bit
mmc0: Failed to initialize a non-removable card
mmc1: SDHCI controller on 7864900.mmc [7864900.mmc] using ADMA 64-bit
~ #
```

### Error Breakdown

| Error | Register Address | Meaning |
|:---|:---|:---|
| `TCXO clk not present (-517)` | `7824900` = eMMC (sdhc_1) | `-517` = `-EPROBE_DEFER` — the TCXO/XO clock source isn't ready when SDHCI probes |
| `Got CD GPIO` | `7824900` = eMMC | Card-detect GPIO triggered (expected for SD, odd for non-removable eMMC) |
| `Failed to initialize a non-removable card` | `mmc0` | eMMC never received a valid clock, so card enumeration failed |
| `mmc1: SDHCI controller on 7864900.mmc` | `7864900` = SD card slot | SD controller initialized but no card likely present |

---

## 3. Root Cause Analysis of eMMC / SDHCI Errors

### Error 1 (PRIMARY): `TCXO clk not present (-517)` — Missing TCXO Clock Reference

**What is TCXO?**  
The SDHCI MSM driver requires a temperature-compensated crystal oscillator (`tcxo` / `xo`) clock as the 3rd clock input alongside `iface` (AHB) and `core` (SDCC). In `msm8917.dtsi`:

```dts
sdhc_1: mmc@7824900 {
    clocks = <&gcc GCC_SDCC1_AHB_CLK>,
             <&gcc GCC_SDCC1_APPS_CLK>,
             <&xo_board>;         ← This is the TCXO reference
    clock-names = "iface", "core", "xo";
```

**The `-517` = `-EPROBE_DEFER` cause:**  
The `xo_board` fixed-clock node exists in `msm8917.dtsi` but on MSM8917/PM8937, the actual XO/TCXO source is managed by the **RPM clock controller** (`rpmcc`). If `rpmcc` hasn't fully initialized when SDHCI probes, it defers and retries — producing the repeated `TCXO clk not present (-517)` lines you see.

> [!IMPORTANT]
> The repeated pattern (6-8 retries) in your photo is the driver retrying after `-EPROBE_DEFER`. The driver **does** eventually get a clock (it proceeds to ADMA init), but the XO path wasn't stable early enough, causing the first initialization attempt to fail and corrupting the eMMC negotiation sequence.

**Fix — Add `mmc-hs400-1_8v` delete and correct clock sequence in your DTS:**

Your `msm8917-nokia-e2m.dts` already has:
```dts
&sdhc_1 {
    vmmc-supply = <&pm8937_l8>;
    vqmmc-supply = <&pm8937_l5>;
    /delete-property/ mmc-hs400-1_8v;   ← Good! HS400 disabled
    status = "okay";
};
```

**Missing properties you need to add:**

```dts
&sdhc_1 {
    vmmc-supply = <&pm8937_l8>;
    vqmmc-supply = <&pm8937_l5>;
    /delete-property/ mmc-hs400-1_8v;
    /* Step down to HS200 — Nokia 2.1 eMMC is 5.1, HS400 needs fine tuning */
    mmc-hs200-1_8v;
    /* Explicit pinctrl (inherits from dtsi but be explicit) */
    pinctrl-0 = <&sdc1_default>;
    pinctrl-1 = <&sdc1_sleep>;
    pinctrl-names = "default", "sleep";
    status = "okay";
};
```

---

### Error 2: `mmc0: Failed to initialize a non-removable card`

**Root cause:** Because the TCXO clock was deferred/unstable during the first probe attempt, the eMMC card (`mmc0`) never received a valid clock signal to respond to CMD0 (GO_IDLE) + CMD1 (SEND_OP_COND). By the time the driver retried, the host controller state may have been corrupted.

**On MSM8917 specifically:** The stock Android kernel uses `bootdevice=7824900.sdhci` in cmdline. Your Nura boot has `root=/dev/mmcblk0p27` — but if `mmc0` never initializes, `mmcblk0` never appears in `/dev/`, causing the root filesystem mount to fail silently (hence you get a shell `~ #` instead of normal boot).

> [!WARNING]
> `mmcblk0p27` is a hardcoded partition number. This assumes the Linux kernel sees the same partition ordering as Android. On MSM8917, Android typically uses `mmcblk0` for eMMC with `p1`-`p28`+ partitions. Verify this is correct by checking partition table from stock recovery.

---

### Error 3: `Got CD GPIO` on eMMC Controller (`7824900.mmc`)

**The DTS issue:**  
The `sdhc_2` (SD card slot) has `cd-gpios = <&tlmm 67 GPIO_ACTIVE_HIGH>` — correct. But the `sdhc_1` (eMMC) in `msm8917.dtsi` has `non-removable;` set. The `Got CD GPIO` message on `7824900.mmc` suggests the driver is seeing a card-detect signal on the eMMC controller, which shouldn't happen. This indicates a **pinctrl conflict or GPIO mux issue** — a GPIO is being incorrectly driven on the eMMC data lines.

---

### Error 4: Kernel Cmdline — `console=ttyMSM0` vs `console=ttyHSL0`

Your stock boot uses:
```
console=ttyHSL0,115200,n8   ← MSM High-Speed UART (stock)
```

Your Nura boot uses:
```
console=ttyMSM0,115200       ← UART mux switch
```

This is **not** directly causing the storage failure, but on MSM8917, `ttyMSM0` requires the BLSP UART driver to initialize before the console is available. During early boot, if any driver panics before `ttyMSM0` is up, you'll see nothing. This is why the shell `~ #` appears without earlier boot messages.

---

## 4. Device Tree (DTS) — Source Origin & Completeness Analysis

### Where Your DTS Comes From

```mermaid
flowchart TD
    A["msm8917.dtsi\nupstream mainline kernel\nmsm89x7-mainline fork"] --> B
    A2["pm8937.dtsi\nupstream mainline"] --> B
    A3["pmi8950.dtsi\nupstream mainline"] --> B
    B["msm8917-nokia-e2m.dts\nYOUR CUSTOM FILE\ndts/ + linux/arch/arm64/boot/dts/qcom/"] --> C
    D["Stock Nokia boot.img\nQCOM BSP DTS (Android)"] -.->|decompiled reference| B
    E["Implementation Plan.md\n19 DTBs extracted from stock\n6 E2M-specific, hardware IDs"] -.->|hardware IDs extracted| B
    C["msm8917-nokia-e2m.dtb\ncompiled output"]
```

### DTS Source: Confirmed Origin

Your DTS is **based on the postmarketOS/msm89x7-mainline kernel tree**, which inherits from the Qualcomm upstream in Linux kernel mainline. The key base files (`msm8917.dtsi`, `pm8937.dtsi`, `pmi8950.dtsi`) are standard upstream files — good foundations.

**What was extracted from the Nokia stock DTB (from your Implementation Plan):**
- `qcom,msm-id = <0x12F 0>` (MSM8917 = decimal 303)  
- `qcom,board-id = <0xA1 0>` (161 decimal)
- PM8937 + PMI8940 PMIC combo
- GPIO assignments: Vol Down = gpio91, SD card-detect = gpio67
- Touch: FocalTech FT5426 on `blsp1_i2c3`, IRQ gpio65, reset gpio64
- Display: OTM1290A panel @ `blsp1_dsi0`

### DTS Completeness Assessment

| Section | Status | Issue |
|:---|:---|:---|
| **SoC base** (`msm8917.dtsi`) | ✅ Upstream mainline | No issues |
| **PMIC** (`pm8937.dtsi`, `pmi8950.dtsi`) | ✅ Upstream mainline | No issues |
| **Display** (simpledrm/framebuffer) | ✅ Working | Done in last commit |
| **Touch** (FT5426) | ✅ Working | Done |
| **eMMC** (`sdhc_1`) | ⚠️ Partial | Missing `mmc-hs200-1_8v`, explicit pinctrl |
| **SD card** (`sdhc_2`) | ⚠️ Partial | CD GPIO correct but pinctrl completeness needs verify |
| **USB** | ✅ Present | dr_mode=peripheral, extcon configured |
| **GPU** (Adreno 308) | ✅ Enabled | `&gpu { status = "okay"; }` |
| **Audio** (WCD9326) | ❌ **Not present** | No I2S/MI2S/codec nodes |
| **Camera** | ❌ **Not present** | No camera sensor nodes (OK for now) |
| **Bluetooth / WiFi** | ❌ **Not present** | Firmware-only — needs firmware extraction |
| **Modem** | ❌ Not mapped | Needs `remoteproc` nodes if wanted |
| **Regulators** | ✅ Core set present | PM8937 LDOs/bucks for display, USB, eMMC |

---

## 5. Missing SDHCI Properties — What Needs to Be Fixed RIGHT NOW

### Fix A: Update `sdhc_1` in your E2M DTS

**File:** `linux/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dts`

```dts
/* CURRENT — incomplete */
&sdhc_1 {
    vmmc-supply = <&pm8937_l8>;
    vqmmc-supply = <&pm8937_l5>;
    /delete-property/ mmc-hs400-1_8v;
    status = "okay";
};

/* FIXED — add these */
&sdhc_1 {
    vmmc-supply = <&pm8937_l8>;
    vqmmc-supply = <&pm8937_l5>;
    /delete-property/ mmc-hs400-1_8v;
    mmc-hs200-1_8v;              /* Step down from HS400 to HS200 */
    pinctrl-0 = <&sdc1_default>;
    pinctrl-1 = <&sdc1_sleep>;
    pinctrl-names = "default", "sleep";
    status = "okay";
};
```

### Fix B: Verify the Correct Root Partition

Your current cmdline has `root=/dev/mmcblk0p27`. This **must be verified**:

```bash
# From lk2nd ADB shell or any recovery:
ls -la /dev/block/bootdevice/by-name/ | grep system

# Or mount system.img from your backup:
sudo mount -o ro,loop /home/giri/Projects/Temp2/Nokia/backup/system.img /tmp/sys_mnt
cat /tmp/sys_mnt/vendor/etc/fstab.qcom  # Shows correct partition paths
sudo umount /tmp/sys_mnt
```

**Better alternative** — use the filesystem label instead of hardcoded number:
```
root=LABEL=pmOS_root
```
(Since you built the rootfs with `-L "pmOS_root"`)

### Fix C: Add SDHCI Debug + Clock Cmdline Flags

Add to boot cmdline in both `extlinux.conf` and `build-nura-rootfs.sh`:
```
sdhci-msm.debug_level=1 mmc_core.use_spi_crc=0
```

---

## 6. How to Extract a Complete Device Tree from Your Backup

### Why You May Need This

The stock Nokia DTB (from `backup/stock_boot_full.img`) contains ~708 KB of device-specific data including **SDHCI tuning parameters**, **DLL phase values**, and **drive-strength calibrations** for HS200/HS400 that are NOT in upstream mainline.

### Method 1 (Best): Extract DTBs from `backup/stock_boot_full.img`

```bash
cd /home/giri/Projects/Temp2/Nokia

# Install tools
sudo apt install device-tree-compiler abootimg
pip3 install extract-dtb

# Step 1: Unpack stock boot image
mkdir -p stock_dtbs
abootimg -x backup/stock_boot_full.img

# Step 2: Extract embedded DTBs from kernel blob
python3 -m extract_dtb zImage -o stock_dtbs/

# Step 3: Decompile all DTBs to DTS
for f in stock_dtbs/*.dtb; do
    dtc -I dtb -O dts -o "${f%.dtb}.dts" "$f" 2>/dev/null && echo "✅ $f"
done

# Step 4: Find Nokia E2M DTS
grep -l "nokia\|e2m\|dynamo\|0xA1\|board-id.*161" stock_dtbs/*.dts

# Step 5: Extract SDHCI tuning values to compare
grep -A 30 "sdhc_1\|7824900" stock_dtbs/msm8917*.dts
```

### Method 2: Extract from `backup/recovery.img`

```bash
mkdir -p recovery_dtbs
abootimg -x backup/recovery.img -f recovery_kernel -r recovery_ramdisk
python3 -m extract_dtb recovery_kernel -o recovery_dtbs/
for f in recovery_dtbs/*.dtb; do
    dtc -I dtb -O dts -o "${f%.dtb}.dts" "$f" 2>/dev/null
done
```

### Method 3: Get Partition Map from `backup/system.img`

```bash
mkdir -p /tmp/sys_mnt
sudo mount -o ro,loop backup/system.img /tmp/sys_mnt

# Get correct partition paths
cat /tmp/sys_mnt/vendor/etc/fstab.qcom 2>/dev/null || \
cat /tmp/sys_mnt/etc/fstab* 2>/dev/null

# Get eMMC device paths used in Android
find /tmp/sys_mnt -name "*.xml" | xargs grep -l "emmc\|sdhci\|mmc" 2>/dev/null | head -5

sudo umount /tmp/sys_mnt
```

### Method 4: Inspect `backup/devcfg.img` for Hardware Tuning

```bash
# devcfg.img contains Qualcomm hardware config — SDHCI DLL phase, drive-strength
binwalk backup/devcfg.img
strings backup/devcfg.img | grep -i "sdc\|mmc\|emmc\|hs400\|hs200\|dll\|phase"
```

### Method 5: Get Live Partition Map via lk2nd ADB

```bash
# Boot lk2nd, then in ADB shell:
adb shell "cat /proc/partitions; ls -la /dev/block/bootdevice/by-name/"
```

---

## 7. Complete Error List with Solutions

### 🔴 Critical — Blocking Storage Access

| # | Error | Root Cause | Solution |
|:---|:---|:---|:---|
| **C1** | `TCXO clk not present (-517)` × 6+ | `xo_board`/RPMCC not ready when SDHCI probes (`-EPROBE_DEFER`) | Add explicit pinctrl to `sdhc_1` DTS; already have `clk_ignore_unused` ✅ |
| **C2** | `mmc0: Failed to initialize a non-removable card` | eMMC never received stable clock — card init failed | Fix `sdhc_1`: add `mmc-hs200-1_8v`, explicit `pinctrl-*` |
| **C3** | `root=/dev/mmcblk0p27` unverified | Hardcoded number may be wrong | Verify via `fstab.qcom` from `system.img`; use `root=LABEL=pmOS_root` |

### 🟡 Important — Will Block Later Phases

| # | Error | Root Cause | Solution |
|:---|:---|:---|:---|
| **I1** | `Got CD GPIO` on eMMC (`7824900`) | Pinctrl/GPIO mux conflict on eMMC controller | Audit `sdc1_default` state; ensure gpio67 only appears in `sdhc_2` |
| **I2** | No audio DTS nodes | WCD9326 codec not mapped | Extract audio nodes from stock DTB (Method 1) |
| **I3** | No WiFi/BT firmware setup | `wcn36xx` / `bcmdhd` not configured | Extract from `dsp.img`/`modem.img`, add to `/lib/firmware` |
| **I4** | `pmos.stowaway` without rootfs partition verified | Stowaway requires correct partition | Verify correct partition (Fix B above) |

### 🟢 Minor / Future Work

| # | Issue | Solution |
|:---|:---|:---|
| **M1** | `console=ttyMSM0` vs `ttyHSL0` | Both work; `ttyHSL0` gives earlier boot messages |
| **M2** | `module_blacklist=msm` too broad | Audit: only need to blacklist `msm_drm` not `msm` entirely |
| **M3** | No Volume Up in mainline DTS | Already present via `pm8937_resin` node ✅ |
| **M4** | GPU DRM conflict with simpledrm | `module_blacklist=msm` handles this for now |

---

## 8. Immediate Action Plan

```mermaid
flowchart TD
    A["Step 1\nExtract DTBs from stock_boot_full.img\nabootimg + extract-dtb"] --> B
    B["Step 2\nDecompile E2M DTB\ndtc -I dtb -O dts\nGet SDHCI tuning values"] --> C
    C["Step 3\nMount system.img\nRead fstab.qcom\nGet correct root= partition"] --> D
    D["Step 4\nFix sdhc_1 DTS\nAdd pinctrl + mmc-hs200-1_8v"] --> E
    E["Step 5\nRebuild DTB + boot.img\nUpdate cmdline with correct root=\nAdd sdhci debug flags"] --> F
    F["Step 6\nTether-boot test\n./tether-boot.sh"] --> G
    G{"mmc0 init OK?"}
    G -->|Yes| H["Step 7\nVerify rootfs mounts\nls /dev/mmcblk0*\nblkid"]
    G -->|No| I["Step 8\nCompare SDHCI params\nwith stock DTB\nApply tuning values"]
```

---

## 9. Quick Diagnostic Commands (Run on Device)

Once you have any shell (lk2nd ADB or Nura SSH at `172.16.42.1`):

```bash
# 1. Check eMMC initialization
dmesg | grep -iE "mmc|sdhci|7824900|7864900|mmcblk|TCXO"

# 2. Check if mmcblk0 appeared
ls /dev/mmcblk*

# 3. Check full partition table
cat /proc/partitions | grep mmcblk0

# 4. Find filesystem labels (to confirm root= target)
blkid | grep mmcblk0

# 5. Check XO clock status
cat /sys/kernel/debug/clk/xo_board/clk_rate 2>/dev/null
cat /sys/kernel/debug/clk/xo_board/clk_enable_count 2>/dev/null

# 6. Check RPMPD status
cat /sys/kernel/debug/pm_domain/*/status 2>/dev/null | head -20
```

---

## 10. Status Summary & Resolution Log (2026-11-26)

| Component | Status | Verification / Fix Applied |
|:---|:---|:---|
| lk2nd secondary bootloader | ✅ Done | `lk2nd-msm8952` chainloads `boot.img` cleanly |
| Boot.img boots, display works | ✅ Done | `simpledrm` @ `0x90001000`, `consoleblank=0` + `/etc/local.d/unblank.start` |
| Touch input (`ft5426`) | ✅ Working | Added `pm8937_l10` (`vcc`) & `pm8937_l6` (`iovcc`) supplies |
| **Internal eMMC (`mmcblk0`)** | ✅ **FIXED** | Added `&xo_board` (19.2 MHz), `&sleep_clk` (32.768 kHz), `sdhc_1` HS200/pinctrl/rpmpd (`mmc0: new HS200 MMC card`, `7.28 GiB`) |
| **USB Network & SSH (`usb0`)** | ✅ **FIXED** | Fixed `6c000.phy` ref clock via `&xo_board`, removed invalid UDC override (`ci_hdrc.0` auto-detected), flushed `usb0` in `ifupdown-ng` |
| **Rootfs Boot (`/sbin/init` & `OpenRC`)** | ✅ **FIXED** | Installed busybox to FHS paths without shadowing `/sbin/ifup`/`/sbin/modprobe`, fixed `fakeroot` ownership & `sudo` setuid, verified `mmcblk1p1` (`/`) + `zram0` + `sshd` |
| **WiFi / BT (`wcnss`)** | ✅ **FIXED** | Added `&wcnss`, `&wcnss_iris` (`wcn3620`), `&wcnss_mem`, fixed `/usr/sbin/msm-firmware-loader.sh` symlink (`wlan0` up @ `02:00:ec:60:d2:d9`) |
| Audio (`WCD9326`) | ⏳ Future | Remaining non-blocking peripheral phase |
