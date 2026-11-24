# Nokia 2.1 (E2M) — Granular Task List with Interdependency Execution Flow

> **Reading this file:** Every task has an ID (`Pn.m`). The `Depends On` column lists exact task IDs that **must be complete and verified** before this task is started. Running tasks out of order is the most common cause of hard-to-debug failures. Follow the flow precisely.

---

## Dependency Graph

```mermaid
flowchart TD
    P0.1 & P0.2 & P0.3 --> P1.1
    P1.1 --> P1.2 --> P1.3 --> P1.4
    P1.4 --> P2.1 --> P2.2 --> P2.3 --> P2.4
    P2.4 --> P3.1 --> P3.2 --> P3.3 --> P3.4 --> P3.5
    P3.5 --> P4.1 & P4.2
    P4.1 & P4.2 --> P4.3 --> P4.4 --> P4.5 --> P4.6
    P4.6 --> P4.7 --> P4.8 --> P4.9
    P4.9 --> P5.1 --> P5.2 --> P5.3 --> P5.4 --> P5.5
    P5.5 --> P6.1 --> P6.2 --> P6.3 --> P6.4 --> P6.5 --> P6.6 --> P6.7
```

---

## Phase 0 — Already Complete ✅

| Task ID | Task | Status |
|:---|:---|:---|
| **P0.1** | Tools installed globally (`gcc-arm-none-eabi` v14.2, `aarch64-linux-gnu` v14.2, `dtc` v1.7.2, `pmbootstrap` v3.1.0, `fastboot`, `adb`) | ✅ DONE |
| **P0.2** | Repos cloned, E2M DTBs extracted, stock DTS decompiled to `msm8917-e2m-mp.dts` | ✅ DONE |
| **P0.3** | `lk2nd` board file + `rules.mk` created; mainline DTS + `Makefile` updated | ✅ DONE |

---

## Phase 1 — lk2nd Bootloader

### P1.1 — Verify Board IDs Against Physical Device

**Depends On:** P0.3  
**Why:** The `qcom,board-id = <0xA1 0>` we extracted is from the TWRP prebuilt's MP DTB. Your physical unit must report the same value. If the board-id differs by even one bit, `lk2nd` silently refuses to match and returns to stock — with zero error messages.

**Command:**
```bash
# Boot phone to stock Fastboot: hold Vol Down + Power
# Connect USB, then:
fastboot getvar all 2>&1 | grep -iE "board|device|variant|platform"
```

**Expected Output:**
```
(bootloader) variant:TA-1036
(bootloader) platform:MSM8917
```

**Hidden Error Trap:**  
If `board-id` is not shown explicitly, compare the Nokia firmware variant (TA-1035, TA-1036, TA-1030) — all share `board-id = <0xA1 0>`. If your variant is not on this list, extract the DTB from *your own* stock `boot.img` using the same method used in P0.2 and re-read the board-id.

**Files Involved:**
- `lk2nd/lk2nd/device/dts/msm8952/msm8917-nokia-e2m.dts` → field `qcom,board-id`

**Verification:** ✅ Board ID confirmed as `0xA1`; `lk2nd,match-device` strings include device string from your unit.

---

### P1.2 — Build lk2nd with Debug Flags

**Depends On:** P1.1  
**Why:** `DEBUG_FBCON=1` prints boot messages directly on the Nokia screen. `LK2ND_FORCE_FASTBOOT=1` prevents `lk2nd` from auto-booting any OS, keeping the Fastboot menu open for safe inspection.

**Command:**
```bash
cd /home/Shaba/Projects/Nokia/lk2nd
make TOOLCHAIN_PREFIX=arm-none-eabi- lk2nd-msm8952 DEBUG_FBCON=1 LK2ND_FORCE_FASTBOOT=1 -j$(nproc)
```

**Expected Output (last lines):**
```
  LD      build-lk2nd-msm8952/lk2nd.elf
  OBJCOPY build-lk2nd-msm8952/lk2nd.img
```

**Hidden Error Traps:**
1. **`arm-none-eabi-gcc: command not found`** → `sudo apt install gcc-arm-none-eabi`
2. **`No module named Crypto`** → `sudo apt install python3-pycryptodome`
3. **`No module named pyasn1`** → `sudo apt install python3-pyasn1-modules`
4. **`msm8917-nokia-e2m.dtb: No such file or directory`** → Verify `msm8917-nokia-e2m.dtb` appears under `ADTBS` in `lk2nd/device/dts/msm8952/rules.mk`

**Files Involved:**
- `lk2nd/lk2nd/device/dts/msm8952/msm8917-nokia-e2m.dts` ← board file
- `lk2nd/lk2nd/device/dts/msm8952/rules.mk` ← must list `msm8917-nokia-e2m.dtb`
- **Output:** `lk2nd/build-lk2nd-msm8952/lk2nd.img`

**Verification:**
```bash
ls -lh build-lk2nd-msm8952/lk2nd.img   # expect 500 KB – 1 MB
file build-lk2nd-msm8952/lk2nd.img     # "Android bootimg"
```

---

### P1.3 — Tether-Boot lk2nd into RAM

**Depends On:** P1.2  
**Why:** `fastboot boot` loads the image directly into RAM. If `lk2nd` crashes or misidentifies the board, holding Power wipes RAM and returns to stock Android. Nothing on internal storage is touched.

**Command:**
```bash
cd /home/Shaba/Projects/Nokia/lk2nd
fastboot boot build-lk2nd-msm8952/lk2nd.img
```

**Expected Behavior on Phone:** Nokia logo → `lk2nd` text prints on screen → Fastboot menu.

**Hidden Error Traps:**
1. **`FAILED (remote: 'unknown reason')`** → Bootloader rejected the image. Confirm `fastboot devices` shows the phone. Try `fastboot oem unlock` if not yet done.
2. **Phone reboots back to stock immediately** → Board-id mismatch. Revisit P1.1 and update `qcom,board-id` or `lk2nd,match-device` in the board DTS.
3. **Screen stays black after boot** → `DEBUG_FBCON` could not init the framebuffer (non-fatal). Proceed to P1.4 to check via `fastboot getvar`.

---

### P1.4 — Confirm lk2nd Board Match (Gate Check)

**Depends On:** P1.3  
**Why:** This is the Phase 1 gate. If `lk2nd` does not report `nokia,e2m`, Phase 2 cannot proceed — mainline Linux would receive the wrong Device Tree.

**Command:**
```bash
fastboot getvar lk2nd:board
fastboot getvar lk2nd:compatible
```

**Expected Output:**
```
(bootloader) lk2nd:board: nokia,e2m
(bootloader) lk2nd:compatible: nokia,e2m
```

**If FAIL:** Edit `lk2nd,match-device` in `msm8917-nokia-e2m.dts` to add the string your device actually reports. Repeat P1.2 → P1.3 → P1.4.

**Verification:** ✅ `lk2nd:compatible` = `nokia,e2m`. Power off phone. Phase 1 complete.

---

## Phase 2 — Headless Mainline Kernel & DTB

### P2.1 — Apply Kernel defconfig

**Depends On:** P1.4  
**Why:** `msm89x7_defconfig` enables the exact drivers the mainline port needs: Qualcomm clock controllers, RPM power management, MSM eMMC, USB RNDIS. Without this, the full kernel build fails or produces an unusable kernel.

**Command:**
```bash
cd /home/Shaba/Projects/Nokia/linux
make ARCH=arm64 CROSS_COMPILE=aarch64-linux-gnu- msm89x7_defconfig
```

**Hidden Error Traps:**
1. **`msm89x7_defconfig: No such file or directory`** → List configs: `ls arch/arm64/configs/ | grep -i msm`. If absent, the repo may be on a different branch. Check `git branch`.
2. **`flex`, `bison`, `bc` missing** → `sudo apt install flex bison bc`

**Verification:**
```bash
grep "CONFIG_ARCH_QCOM=y" .config
grep "CONFIG_USB_GADGET=y" .config   # both must match
```

---

### P2.2 — DTB-Only Compile Test

**Depends On:** P2.1  
**Why:** Compile only the Nokia E2M DTB (not the full kernel, 30+ min) to catch DTS syntax errors in under 60 seconds.

**Command:**
```bash
cd /home/Shaba/Projects/Nokia/linux
make ARCH=arm64 CROSS_COMPILE=aarch64-linux-gnu- qcom/msm8917-nokia-e2m.dtb
```

**Expected Output:**
```
  DTC     arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dtb
```

**Hidden Error Traps:**
1. **`ERROR: undefined label '&pm8937_resin'`** → This label is defined in `pm8937.dtsi`. Verify `#include "pm8937.dtsi"` is present in `msm8917-nokia-e2m.dts`.
2. **`ERROR: undefined label '&sdhc_1'`** → Defined in `msm8917.dtsi`. Verify `#include "msm8917.dtsi"` is present.
3. **`ERROR: undefined label '&usb'`** → Same fix as above.
4. **DTS not in Makefile** → Verify `dtb-$(CONFIG_ARCH_QCOM) += msm8917-nokia-e2m.dtb` exists in `arch/arm64/boot/dts/qcom/Makefile`.
5. **`Warning: Property ... is redefining`** → Duplicate property in DTS — remove it.

**Files Involved:**
- `linux/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dts` ← your DTS
- `linux/arch/arm64/boot/dts/qcom/msm8917.dtsi` ← SoC base (read-only reference)
- `linux/arch/arm64/boot/dts/qcom/pm8937.dtsi` ← PMIC base
- **Output:** `linux/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dtb`

**Verification:**
```bash
file arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dtb
# "Device Tree Blob version 17, size=..."
```

---

### P2.3 — Full Kernel Build via pmbootstrap

**Depends On:** P2.2, P3.1 *(run P3.1 first to initialize pmbootstrap target)*  
**Why:** `--envkernel` builds inside pmbootstrap's Alpine Linux chroot using Alpine-pinned tools, then packages the kernel as a `.apk`. Building outside pmbootstrap produces a binary that cannot be automatically packaged into Nura.

**Command:**
```bash
cd /home/Shaba/Projects/Nokia/linux
pmbootstrap build linux-postmarketos-qcom-msm89x7 --envkernel
```

**Expected Duration:** 20–45 minutes.

**Hidden Error Traps:**
1. **`pmbootstrap: device not found: qcom-msm89x7`** → Run P3.1 (`pmbootstrap init`) first.
2. **`implicit declaration of function`** → Compiler mismatch. Never use `--no-chroot`. Let pmbootstrap manage the build environment entirely.
3. **`Out of disk space`** → pmbootstrap work dir is `~/.local/var/pmbootstrap`. You have 53 GB free on `/home` — this is fine.
4. **Host OOM** → Close browser. Add `--jobs 2` to limit parallelism.

**Output:** `~/.local/var/pmbootstrap/packages/edge/aarch64/linux-postmarketos-qcom-msm89x7-*.apk`

**Verification:**
```bash
ls ~/.local/var/pmbootstrap/packages/edge/aarch64/linux-postmarketos-qcom-msm89x7-*.apk
# File must exist
```

---

### P2.4 — Verify E2M DTB Inside Kernel Package

**Depends On:** P2.3  
**Why:** The `.apk` must contain `msm8917-nokia-e2m.dtb`. If missing, pmbootstrap silently uses a generic fallback DTB that does not match Nokia hardware.

**Command:**
```bash
PKG=$(ls ~/.local/var/pmbootstrap/packages/edge/aarch64/linux-postmarketos-qcom-msm89x7-*.apk | head -1)
tar -tzf "$PKG" | grep nokia
```

**Expected Output:**
```
./boot/dtbs/qcom/msm8917-nokia-e2m.dtb
```

**If FAIL:** The Makefile entry was not picked up. Clean: `pmbootstrap zap -p`. Confirm `Makefile` entry exists. Repeat P2.3.

**Verification:** ✅ DTB present in package. Phase 2 complete.

---

## Phase 3 — pmbootstrap: Headless Nura OS Image

### P3.1 — pmbootstrap init

**Depends On:** P2.2 *(can run before P2.3 — pmbootstrap init does not trigger a build)*

**Why:** Creates the device-specific build configuration all subsequent pmbootstrap commands read.

**Command:**
```bash
pmbootstrap init
```

**Interactive Prompts — Answer Exactly:**
```
Channel:              edge
Vendor:               qcom
Device codename:      msm89x7
Username:             user
User interface:       none
Extra packages:       postmarketos-mkinitfs-hook-debug-shell
```

**Hidden Error Trap:** Device `msm89x7` not found → type `qcom` as vendor first, then `msm89x7`.

**Output:** `~/.config/pmbootstrap.cfg`

**Verification:**
```bash
grep "device" ~/.config/pmbootstrap.cfg
# device = qcom-msm89x7
```

---

### P3.2 — Build Nura Rootfs

**Depends On:** P3.1, P2.4  
**Why:** `--no-fde` skips disk encryption. Encryption requires PIN entry at boot — an obstacle for bring-up and headless server use. Add later after stable booting is confirmed.

**Command:**
```bash
pmbootstrap install --no-fde
```

**Expected Duration:** 10–20 minutes.

**Hidden Error Traps:**
1. **`no space left on device`** → `df -h /tmp`; ensure 2+ GB free.
2. **`kernel package not found`** → Ensure P2.3 succeeded and `.apk` exists.

**Output:** `~/.local/var/pmbootstrap/chroot_native/home/user/rootfs/qcom-msm89x7.img`

---

### P3.3 — Tether-Boot lk2nd (Stock Fastboot → RAM)

**Depends On:** P3.2  
**Why:** `pmbootstrap flasher boot` sends the Nura boot image via Fastboot. Nokia's stock Fastboot cannot receive a mainline Linux boot image correctly. Only `lk2nd`'s Fastboot can. Load `lk2nd` first.

**Command:**
```bash
fastboot boot /home/Shaba/Projects/Nokia/lk2nd/build-lk2nd-msm8952/lk2nd.img
# Wait for lk2nd Fastboot menu on phone screen
```

**Hidden Error Trap:** Do NOT run `pmbootstrap flasher boot` before this. Sending Nura to stock Fastboot may cause a temporary soft-lock (recoverable: hold Power).

---

### P3.4 — Tether-Boot Nura via pmbootstrap

**Depends On:** P3.3  
**Why:** Only `lk2nd`'s Fastboot correctly passes the Nokia E2M Device Tree to Linux.

**Command:**
```bash
pmbootstrap flasher boot
```

**Expected Behavior:** Phone screen may go dark (headless = no display driver yet). Wait 20–30 seconds.

**Hidden Error Traps:**
1. **`fastboot: device unauthorized`** → Still connected to stock Fastboot, not `lk2nd`. Repeat P3.3.
2. **`fastboot: command not found` inside pmbootstrap** → Verify `which fastboot` = `/usr/bin/fastboot`.

---

### P3.5 — Verify USB SSH into Nura (Gate Check)

**Depends On:** P3.4

**Commands:**
```bash
ip a | grep -A3 "usb0\|enp"       # check for USB interface
telnet 172.16.42.1                 # if no USB interface (stuck in initramfs)
ssh user@172.16.42.1              # if USB interface exists

# Inside Nura:
uname -a
lsblk
dmesg | grep -iE "err|fail|panic" | head -30
```

**Expected:**
```
Linux localhost 6.x.x-postmarketos-qcom-msm89x7 ... aarch64
NAME        MAJ:MIN RM  SIZE
mmcblk0     179:0    0  7.4G     ← eMMC healthy
```

**Hidden Error Traps:**
1. **No `usb0` after 30 s** → USB RNDIS failed; `&usb` / `&usb_hs_phy` DTS nodes misconfigured. Use `telnet 172.16.42.1` to reach debug-shell and read `dmesg`.
2. **`telnet` connects but `uname` hangs** → Kernel booted but rootfs did not mount. Check `dmesg` for `mmcblk0` errors.

**Verification:** ✅ SSH works; `uname -r` mainline; `lsblk` shows eMMC; zero panics. Phase 3 complete.

---

## Phase 4 — Headed Bring-up (Display · Touch · GPU)

> [!IMPORTANT]
> Leave USB SSH session open for the ENTIRE duration of Phase 4. It is your only debug channel if the display fails.

### P4.1 — Identify Panel String from Stock Android

**Depends On:** P3.5 *(headless must work first; boot back to stock Android for this step)*

**Command:**
```bash
adb shell cat /proc/cmdline | tr ' ' '\n' | grep -i "panel\|dsi\|lcd"
```

**If empty:** Search in decompiled stock DTS:
```bash
grep "mdss-dsi-panel-name" /home/Shaba/Projects/Nokia/stock/dtbs/msm8917-e2m-mp.dts | head -5
```

**Record the panel string exactly** (e.g., `hx8394f_truly_720p_video`).

---

### P4.2 — Identify Touchscreen IC

**Depends On:** P3.5 *(parallel with P4.1)*

**Command:**
```bash
adb shell cat /proc/bus/input/devices | grep -A5 "Name="
```

**Common Nokia 2.1 ICs:** FocalTech FT5346 (driver: `edt-ft5x06`) or Goodix GT9xx (driver: `goodix`).

**If not found via adb:** Search stock DTS: `grep -n "i2c\|touch\|ctp" /home/Shaba/Projects/Nokia/stock/dtbs/msm8917-e2m-mp.dts | head -20`

**Record:** IC model, I2C bus number, I2C hex address, interrupt GPIO, reset GPIO.

---

### P4.3 — Clone Panel Driver Generator

**Depends On:** P4.1

**Command:**
```bash
cd /home/Shaba/Projects/Nokia
git clone --recursive https://github.com/msm89x7-mainline/linux-panel-drivers.git linux-panel-drivers
```

**Hidden Error Trap:** The `--recursive` flag is mandatory. Without it the generator submodule is absent and `generate.sh` fails silently.

**Verification:**
```bash
ls linux-panel-drivers/generator/mdss_dsi_panel_driver_generator.py
```

---

### P4.4 — Auto-Generate Panel C Driver

**Depends On:** P4.1, P4.3

**Why:** The MIPI DSI panel requires hundreds of proprietary initialization byte sequences. The generator reads them from the stock DTB, saving weeks of manual reverse engineering.

**Commands:**
```bash
cd /home/Shaba/Projects/Nokia/linux-panel-drivers
cp /home/Shaba/Projects/Nokia/stock/dtbs/"15_dtbdump_Qualcomm_Technologies,_Inc._MSM8917-PMI8940_MTP_-_E2M_MP.dtb" dtb/nokia-e2m-mp.dtb
# Edit config/ to point to your panel string from P4.1
./generate.sh ../linux
```

**Hidden Error Traps:**
1. **`panel not found in DTB`** → The panel string must exactly match a node. Use `grep -n "mdss-dsi-panel-name" stock/dtbs/msm8917-e2m-mp.dts` to find the exact string.
2. **Multiple panel nodes** → Use the one matching P4.1; ignore the `Simulator` panels.

**Output:** New `.c` panel driver in `linux/drivers/gpu/drm/panel/`.

---

### P4.5 — Add Display Nodes to Kernel DTS

**Depends On:** P4.4

**File:** `linux/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dts`

**Nodes to Add (reference: `msm8917-xiaomi-wingtech.dtsi`):**
```dts
&mdss {
    status = "okay";
};

&dsi0 {
    status = "okay";
    panel: panel@0 {
        compatible = "nokia,e2m-panel";   /* set after P4.4 */
        reg = <0>;
        /* add vdd, reset-gpios, backlight from stock DTS */
    };
};

&dsi0_phy {
    status = "okay";
};
```

**Hidden Error Traps:**
1. **`&dsi0` label not found** → `grep -n "dsi0\|mdss" linux/arch/arm64/boot/dts/qcom/msm8917.dtsi`
2. **Reset GPIO wrong** → Search: `grep "platform-reset-gpio\|panel-rst" stock/dtbs/msm8917-e2m-mp.dts`
3. **Backlight supply wrong** → Search: `grep "bklight\|backlight" stock/dtbs/msm8917-e2m-mp.dts`

**After editing, DTB-only compile test:**
```bash
cd /home/Shaba/Projects/Nokia/linux
make ARCH=arm64 CROSS_COMPILE=aarch64-linux-gnu- qcom/msm8917-nokia-e2m.dtb
```

---

### P4.6 — Add Panel Detection to lk2nd Board File

**Depends On:** P4.4, P4.5

**Why:** Without this, `lk2nd` cannot tell mainline Linux which physical panel is connected. The kernel cannot select the panel compatible string → black screen even if DTS nodes are correct.

**File:** `lk2nd/lk2nd/device/dts/msm8952/msm8917-nokia-e2m.dts`

**Add inside `&lk2nd` block:**
```dts
panel {
    compatible = "nokia,e2m-panel", "lk2nd,panel";

    qcom,mdss_dsi_hx8394f_truly_720p_video {   /* use your P4.1 panel string */
        compatible = "nokia,e2m-hx8394f";
    };
};
```

**Rebuild lk2nd (debug mode):**
```bash
cd /home/Shaba/Projects/Nokia/lk2nd
make TOOLCHAIN_PREFIX=arm-none-eabi- lk2nd-msm8952 DEBUG_FBCON=1 LK2ND_FORCE_FASTBOOT=1 -j$(nproc)
```

---

### P4.7 — Add Touchscreen I2C Node to Kernel DTS

**Depends On:** P4.2, P4.5

**File:** `linux/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dts`

**Example for FocalTech FT5346 (adjust bus/address/GPIOs from P4.2):**
```dts
&blsp1_i2c3 {    /* verify bus from stock DTS grep */
    status = "okay";
    touchscreen@38 {
        compatible = "edt,edt-ft5306";
        reg = <0x38>;
        interrupts-extended = <&tlmm 65 IRQ_TYPE_EDGE_FALLING>;
        reset-gpios = <&tlmm 64 GPIO_ACTIVE_LOW>;
        vcc-supply = <&pm8937_l22>;
        iovcc-supply = <&pm8937_l6>;
        touchscreen-size-x = <720>;
        touchscreen-size-y = <1280>;
    };
};
```

**Hidden Error Traps:**
1. **Wrong I2C bus** → `grep -n "i2c@\|blsp" stock/dtbs/msm8917-e2m-mp.dts | head -15`
2. **Driver not in kernel config** → Add `CONFIG_TOUCHSCREEN_EDT_FT5X06=y` to `.config`, then rebuild.

---

### P4.8 — Enable Freedreno GPU Node

**Depends On:** P4.5

**File:** `linux/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dts`

```dts
&gpu {
    status = "okay";
};
```

**GPU Firmware extraction (for Phase 5):**
```bash
adb pull /vendor/firmware_mnt/image/a308_zap.mbn /home/Shaba/Projects/Nokia/stock-firmware/
```

**Hidden Error Trap:** Verify `&gpu` exists: `grep -n "^&gpu\|: gpu" linux/arch/arm64/boot/dts/qcom/msm8917.dtsi`

---

### P4.9 — Full Rebuild, Boot, Verify Display (Phase 4 Gate)

**Depends On:** P4.5, P4.6, P4.7, P4.8

**Commands:**
```bash
# Rebuild kernel
cd /home/Shaba/Projects/Nokia/linux
pmbootstrap build linux-postmarketos-qcom-msm89x7 --envkernel

# Rebuild rootfs
pmbootstrap install --no-fde

# Tether-boot lk2nd (stock Fastboot)
fastboot boot /home/Shaba/Projects/Nokia/lk2nd/build-lk2nd-msm8952/lk2nd.img

# Tether-boot Nura
pmbootstrap flasher boot
```

**Verify via USB SSH (keep alive!):**
```bash
ssh user@172.16.42.1
dmesg | grep -iE "drm|dsi|panel|touch"
ls /dev/dri/        # expect: renderD128 card0
```

**If screen is black (SSH alive):**
```bash
dmesg | grep -iE "dsi|drm|panel" | grep -i "err\|fail\|timeout"
# Common: "panel: failed to prepare"  → wrong init sequence
# Common: "dsi0: timeout"             → reset GPIO wrong polarity
```

**Verification:** ✅ Screen shows Nura splash; `evtest` shows touch events; `/dev/dri/renderD128` exists. Phase 4 complete.

---

## Phase 5 — Wireless, Audio & Battery

### P5.1 — Extract Stock Firmware from Android

**Depends On:** P4.9 *(boot back to stock Android)*

**Command:**
```bash
mkdir -p /home/Shaba/Projects/Nokia/stock-firmware
adb pull /vendor/firmware_mnt/image/ /home/Shaba/Projects/Nokia/stock-firmware/
adb pull /vendor/firmware/ /home/Shaba/Projects/Nokia/stock-firmware/vendor-fw/
```

**Key files to confirm:**
```
wcnss.b00 – wcnss.b35   ← Wi-Fi/BT
adsp.b00 – adsp.b25     ← audio DSP
a308_zap.mbn             ← GPU zap shader
```

**Hidden Error Trap:** If `/vendor/firmware_mnt/` is empty, boot to stock Android (not Fastboot) and retry. The partition is only mounted after Android boots.

---

### P5.2 — Install Firmware into Nura Rootfs

**Depends On:** P5.1

**Commands:**
```bash
pmbootstrap chroot
mkdir -p /lib/firmware/qcom/
cp /home/Shaba/Projects/Nokia/stock-firmware/* /lib/firmware/qcom/
exit
```

**Hidden Error Trap:** Wi-Fi WCNSS PIL expects specific filenames. After booting, run `dmesg | grep wcnss` to see the exact path the kernel requests and rename/symlink accordingly.

---

### P5.3 — Enable Battery & Charging DTS Nodes

**Depends On:** P5.2

**File:** `linux/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dts`

**Cross-reference from stock DTS** (`grep -n "charger\|qpnp-fg\|pmi8940" stock/dtbs/msm8917-e2m-mp.dts`):
```dts
&pmi8940_charger {
    status = "okay";
};
&pmi8940_fg {
    status = "okay";
};
```

**Verification:**
```bash
ssh user@172.16.42.1
cat /sys/class/power_supply/battery/capacity
cat /sys/class/power_supply/usb/present
```

---

### P5.4 — Add ALSA UCM Audio Profiles

**Depends On:** P5.1

**Commands:**
```bash
cd /home/Shaba/Projects/Nokia
git clone https://github.com/msm89x7-mainline/alsa-ucm-conf.git
pmbootstrap chroot
# Copy UCM profiles to /usr/share/alsa/ucm2/ inside chroot
```

---

### P5.5 — Verify Wireless, Audio, Battery (Phase 5 Gate)

**Depends On:** P5.2, P5.3, P5.4

**Commands (inside Nura SSH):**
```bash
nmcli device wifi list                      # Wi-Fi networks visible?
nmcli device wifi connect "SSID" password "PASS"
speaker-test -t wav -c 2                    # audio output?
cat /sys/class/power_supply/battery/capacity # battery %?
```

**Verification:** ✅ All three subsystems functional. Phase 5 complete.

---

## Phase 6 — Permanent Install, UI & Hardening

### P6.1 — Rebuild lk2nd for Production

**Depends On:** P4.9 *(all hardware verified)*

**Command:**
```bash
cd /home/Shaba/Projects/Nokia/lk2nd
make TOOLCHAIN_PREFIX=arm-none-eabi- lk2nd-msm8952 -j$(nproc)
# Note: NO LK2ND_FORCE_FASTBOOT=1 — production build auto-boots
```

---

### P6.2 — Flash lk2nd Permanently to Boot Partition

**Depends On:** P6.1

> [!CAUTION]
> First permanent write. If `lk2nd.img` is broken the phone will not boot. P1.4 must have passed.

**Command:**
```bash
# Boot phone to STOCK Fastboot (hold Vol Down + Power)
fastboot flash boot /home/Shaba/Projects/Nokia/lk2nd/build-lk2nd-msm8952/lk2nd.img
fastboot reboot
```

**Immediately after `fastboot reboot`:** Hold Volume Down the moment you feel vibration or see the Nokia logo → enters `lk2nd` Fastboot.

---

### P6.3 — Install Rootfs to microSD

**Depends On:** P6.2

**Commands:**
```bash
# Identify microSD on host (verify by size, NOT device name)
lsblk | grep -v loop

pmbootstrap install --no-fde --sdcard=/dev/sdX   # replace sdX carefully
```

**Hidden Error Trap:** Writing to the wrong device destroys data. Run `lsblk` before AND after inserting the microSD to identify the correct node with certainty.

---

### P6.4 — Flash Kernel from lk2nd Fastboot

**Depends On:** P6.2 *(must be in lk2nd Fastboot)*

**Command:**
```bash
fastboot getvar lk2nd:board   # confirm: nokia,e2m
pmbootstrap flasher flash_kernel
fastboot reboot
```

---

### P6.5 — Select and Configure UI

**Depends On:** P6.3

| UI | RAM at Idle | Best For | pmbootstrap name |
|:---|:---|:---|:---|
| **Sxmo** (Sway) | ~200 MB | Phone usage, gestures | `sxmo-de-sway` |
| **Sxmo** (dwm) | ~150 MB | Maximum performance | `sxmo-de-dwm` |
| **XFCE4** | ~350 MB | USB OTG keyboard+mouse | `xfce4` |

```bash
pmbootstrap init      # re-run, change UI selection
pmbootstrap install --no-fde --sdcard=/dev/sdX
```

---

### P6.6 — Enable ZRAM (Critical for 1 GB RAM)

**Depends On:** P6.3 *(inside Nura via SSH)*

```bash
ssh user@172.16.42.1
apk update && apk add zram-init
rc-update add zram-init default
reboot

# After reboot:
free -h          # ZRAM should show ~500 MB swap
swapon --show
```

---

### P6.7 — Configure Wi-Fi for Wireless SSH

**Depends On:** P5.5, P6.3

```bash
nmcli device wifi connect "YourSSID" password "YourPassword"
ip a | grep "inet "   # note IP address
# From host:
ssh user@<nokia-wifi-ip>   # wireless SSH without USB cable
```

---

## Final Verification Checklist

```bash
ssh user@<nokia-ip>
uname -r                                          # mainline kernel version
free -h                                           # ZRAM active, ~1.5 GB usable
df -h /                                           # rootfs on microSD mounted
uptime                                            # stable, no panics
cat /sys/class/power_supply/battery/capacity      # battery %
nmcli connection show --active                    # Wi-Fi connected
ls /dev/dri/                                      # renderD128 = GPU active
evtest                                            # touchscreen events on tap
```

**🏁 If all pass: Nokia 2.1 is a fully functional mainline Linux device.**

---

## Execution Order Quick-Reference

```
P0.1 → P0.2 → P0.3
                 ↓
               P1.1 → P1.2 → P1.3 → P1.4
                                        ↓
                       P3.1 (pmbootstrap init — can run here)
                                        ↓
                               P2.1 → P2.2 → P2.3 → P2.4
                                                        ↓
                                               P3.2 → P3.3 → P3.4 → P3.5
                                                                        ↓
                                                               P4.1 (parallel) P4.2
                                                                        ↓
                                                               P4.3 → P4.4 → P4.5 → P4.6 → P4.7 → P4.8 → P4.9
                                                                                                               ↓
                                                                                              P5.1 → P5.2 → P5.3 → P5.4 → P5.5
                                                                                                                              ↓
                                                                                             P6.1 → P6.2 → P6.3 → P6.4 → P6.5 → P6.6 → P6.7
```
