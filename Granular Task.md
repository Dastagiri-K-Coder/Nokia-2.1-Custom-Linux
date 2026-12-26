# Nokia 2.1 (E2M) — Granular Task List with Archive & Updated Targets

> **Fast-Resume Memory:** Start new chats with [Memory.md](./Memory.md) for the compact chronological state, host-migration checklist, and verified working-tree summary.  
> **Reading this file:** Every task has an ID (`Pn.m`). Phases **P0–P8** (Baseline + Targets 1–5: Battery, Adreno 308 GPU/DRM/Display Lighting, Audio, Wi-Fi, Bluetooth, GPS/Location, Phosh UI & Camera `S5K4H7`+`GC5025`) are **✅ ARCHIVED (Complete & Verified Live)** as of `2026-12-13`. Phases **P9–P10** (Targets 6–7) remain the active roadmap. Follow `Depends On` strictly so hardware dependencies never cause false failures.

---

## Dependency Graph

```mermaid
flowchart TD
    subgraph ARCHIVE ["✅ ARCHIVE — Completed & Verified Live (P0–P8)"]
        P0["P0.1–P0.3: Setup, Backups & Stock DTB Extraction ✅"]
        P1["P1.1–P1.4: lk2nd Port, Match & SimpleFB ✅"]
        P2["P2.1–P2.4: Kernel DTS, OTM1290A Drivers, simpledrm & Touch ✅"]
        P3["P3.1–P3.5: build-nura-rootfs.sh, eMMC HS200, USB SSH & wcn36xx ✅"]
        P4["P4.1–P4.5: PMI8940 Battery & Charging ✅"]
        P5["P5.1–P5.4: Adreno 308 GPU, msm DRM/KMS & Display Lighting ✅"]
        P6["P6.1–P6.5: Audio (ADSP, WCD, AW8738, WAS4761Q, UCM2) ✅"]
        P7["P7.1–P7.4: Wi-Fi, Bluetooth & GPS/Location Runtime ✅"]
        P8["P8.1–P8.4: Camera (CCI, CAMSS, S5K4H7 & GC5025 Live Capture) ✅"]
        P0 --> P1 --> P2 --> P3
        P3 --> P4 --> P5
        P4 --> P6
        P3 --> P7
        P5 --> P8
    end

    P4 & P5 & P6 & P7 --> P9.1 --> P9.2 --> P9.3 --> P9.4
    P4 & P9.3 --> P10.1 --> P10.2 --> P10.3 --> P10.4
```

---

## Archive — Completed Phases (P0–P8) ✅

> [!NOTE]
> The original Nov 22 task list used `pmbootstrap` commands (`P2.3`–`P3.5`) and placeholder Phase 4–6 tasks (`&pmi8940_charger`, unverified panel detection, etc.). All foundational tasks below are **completed and verified live** using the project's actual rootless pipeline (`build-nura-rootfs.sh` + `tether-boot.sh`), and are archived here for traceability.

### Archive: Phase 0 — Setup, Backups & Stock Hardware Research ✅ DONE

| Task ID | Task | Outcome / Artifacts | Status |
|:---|:---|:---|:---|
| **P0.1** | Host toolchains installed (`gcc-arm-none-eabi`, `aarch64-linux-gnu`, `dtc`, `abootimg`, `adb`, `fastboot`, `proot`, `fakeroot`, `tools/venv`) | Ready on Debian 13 host | ✅ ARCHIVED |
| **P0.2** | Repos cloned (`lk2nd`, `linux`, `linux-panel-drivers`); 1.9 GB stock eMMC partitions backed up (`backup/`); 19 stock DTBs extracted & `15_..._E2M_MP.dtb` decompiled | `stock/dtbs/msm8917-e2m-mp.dts`, `backup/sha256sums.txt` | ✅ ARCHIVED |
| **P0.3** | Hardware IDs & peripherals mapped (`msm-id 0x12F`, `board-id 0xA1`, PM8937+PMI8940, Vol keys, SD CD `gpio67`, FT5426 touch, OTM1290A) | Documented in DTS & `Nokia.txt` | ✅ ARCHIVED |

### Archive: Phase 1 — `lk2nd` Secondary Bootloader ✅ DONE

| Task ID | Task | Outcome / Artifacts | Status |
|:---|:---|:---|:---|
| **P1.1** | Board IDs & match strings configured (`E2M`, `dynamo2`, `Dynamo_00EEA`) | `dts/lk2nd-msm8917-nokia-e2m.dts` | ✅ ARCHIVED |
| **P1.2** | Panel matching (`otm1290a_720p_video_txd_mp` / `hlt_mp`) & `lk2nd,pass-simplefb` added | `lk2nd/lk2nd/device/dts/msm8952/msm8917-nokia-e2m.dts` (`7f9bfef4a`) | ✅ ARCHIVED |
| **P1.3** | `lk2nd-msm8952` compiled & packaged (`nura-build/output/lk2nd.img`, 295 KB) | `lk2nd/build-lk2nd-msm8952/lk2nd.img` | ✅ ARCHIVED |
| **P1.4** | Verified live RAM tether-boot (`tether-boot.sh`) & clean poweroff (`poweroff.sh`) | `nokia,e2m` board match confirmed | ✅ ARCHIVED |

### Archive: Phase 2 — Mainline Kernel DTS, Panel Drivers & Display/Touch Bring-up ✅ DONE

| Task ID | Task | Outcome / Artifacts | Status |
|:---|:---|:---|:---|
| **P2.1** | Active mainline kernel tree (`7.1.3-msm89x7`) & `.config` prepared | `linux/.config` synced with `nura-build/rootfs/boot/config` | ✅ ARCHIVED |
| **P2.2** | `msm8917-nokia-e2m.dts` created & registered in `arch/arm64/boot/dts/qcom/Makefile`; DTB compiled | `msm8917-nokia-e2m.dtb` | ✅ ARCHIVED |
| **P2.3** | Panel drivers generated via `linux-panel-drivers/config/nokia-e2m.sh`; BSP code archived | `panel-nokia-e2m-otm1290a{,-hlt}.{c,ko,ko.zst}`, `archive/panels/` | ✅ ARCHIVED |
| **P2.4** | Continuous splash `simpledrm` handoff (`0x90001000`, `no-map`, MDSS clocks, `consoleblank=0`, `unblank.start`) + `ft5426` touch + Vol keys verified | Commit `7f9bfef4a` & `19c0da6d5` | ✅ ARCHIVED |

### Archive: Phase 3 — Rootless Rootfs, eMMC Storage, USB SSH & `wcn36xx` Registration ✅ DONE

| Task ID | Task | Outcome / Artifacts | Status |
|:---|:---|:---|:---|
| **P3.1** | Replaced `pmbootstrap` flow with rootless `build-nura-rootfs.sh` (`apk.static` + `proot` + `fakeroot`) | `nura-rootfs.img` (1.2 GB `pmOS_root`) + `boot.img` (32 MB `pmos.stowaway`) | ✅ ARCHIVED |
| **P3.2** | Fixed `&xo_board` (19.2 MHz), `&sleep_clk` (32.768 kHz), and `sdhc_1` HS200/pinctrl/`rpmpd` | `mmc0: new HS200 MMC card` (`mmcblk0p1`–`p63`, 7.28 GiB) | ✅ ARCHIVED |
| **P3.3** | Fixed OpenRC `/sbin/init`, BusyBox FHS symlinks, `fakeroot` permissions, and `zram0` (1024 MiB `zstd`) | MicroSD `mmcblk1p1` boots cleanly (`19c0da6d5`) | ✅ ARCHIVED |
| **P3.4** | Fixed `6c000.phy` XO ref clock, `ci_hdrc.0` gadget, `usb0` (`172.16.42.1/24`), `unudhcpd`, `sshd` | `ssh user@172.16.42.1` verified live | ✅ ARCHIVED |
| **P3.5** | Added `&wcnss`, `&wcnss_iris` (`qcom,wcn3620`), `&wcnss_mem`; fixed `msm-firmware-loader` symlinks | `wcn36xx` registered, `wlan0` exposed (currently `DOWN`) | ✅ ARCHIVED |

---

### Archive: Phase 4 (Target 1) — Battery & Charging (`PMI8940`) ✅ DONE

### P4.1 — Audit PMI8940 Hardware vs Mainline `qcom-smbchg` & `pmi8994_fg` — ✅ ARCHIVED (Static Audit)

**Depends On:** P3.5  
**Why:** Old task notes assumed `&pmi8940_charger` and `&pmi8940_fg`, which do not exist in `pmi8950.dtsi`. Active DTS includes `pmi8950.dtsi`, which defines `pmi8950_smbcharger` (`qcom,pmi8950-smbchg` @ `0x1000`) and `pmi8950_fg` (`qcom,pmi8996-fg` @ `0x4000`). Stock Nokia DTS identifies `qcom,pmic-id = <0x10019 0x20040 0x0 0x0>` (**PM8937 + PMI8940**) and `qcom,gui-version = "PMI8950GUI - 2.0.0.16"`, but neither mainline driver explicitly lists `pmi8940`. Register compatibility **must** be verified before enabling charger/FG nodes.

**Command:**
```bash
cd /home/giri/Projects/Temp2/Nokia
# Inspect stock PMI8940 charger/FG blocks (SPMI slave 0x2)
sed -n '9234,9334p' stock/dtbs/msm8917-e2m-mp.dts
# Compare against upstream pmi8950.dtsi and driver match tables
cat linux/arch/arm64/boot/dts/qcom/pmi8950.dtsi
grep -n -C 5 "smbchg_id_table\|smbchg_pmi8950_data" linux/drivers/power/supply/qcom-smbchg.c linux/drivers/power/supply/qcom-smbchg.h
grep -n -C 8 "sram_regs_rev\|fg_match_id_table" linux/drivers/power/supply/pmi8994_fg.c
```

**Verification:** ✅ Static register & IRQ audit passed: stock PMI8940 (`0x1000`–`0x1600` 31 charger IRQs + `0x4000`/`0x4400` `soc-delta`/`mem-avail` FG IRQs, `PMI8950GUI - 2.0.0.16`) matches `pmi8950.dtsi` (`qcom,pmi8950-smbchg` + `qcom,pmi8996-fg`). Note: `pmi8950_vadc` `VADC_VCHG_SNS` (`0x02`) vs stock `chan@3` is non-blocking because `qcom-smbchg.c` and `pmi8994_fg.c` do not read VADC IIO channels; FG SRAM layout (`sram_regs_rev3` vs `rev1`) still needs live probe confirmation in P4.5.

---

### P4.2 — Audit Stock Battery Profiles & Kernel Config Options — ✅ DONE

**Depends On:** P4.1  
**Why:** Stock DTS ships two distinct batteries (`FIH HE338COS` 4100 mAh @ 100 kΩ ID and `FIH HE341LISHEN` 4000 mAh @ 200 kΩ ID). Additionally, `Updates.txt` flagged `CONFIG_CHARGER_QCOM_SMBCHG` and `CONFIG_BATTERY_PMI8994_FG` as disabled in `msm8916_defconfig`, whereas `linux/.config` & `nura-build/rootfs/boot/config` (`7.1.3-msm89x7`) already build them as `=y`. Confirm both config paths and exact charge parameters.

**Command:**
```bash
cd /home/giri/Projects/Temp2/Nokia
# Inspect stock batterydata profiles
sed -n '11196,11231p' stock/dtbs/msm8917-e2m-mp.dts
# Check both defconfig and active 7.1.3-msm89x7 kernel config
grep -E "CONFIG_CHARGER_QCOM_SMBCHG|CONFIG_BATTERY_PMI8994_FG" \
    linux/arch/arm64/configs/msm8916_defconfig \
    linux/.config \
    nura-build/rootfs/boot/config || true
```

**Expected Findings:**
- `HE338COS`: `nom-batt-capacity-mah = <0x1004>` (4100 mAh), `batt-id-kohm = <0x64>` (100 kΩ), `max-voltage-uv = <0x432380>` (4.4 V), charger `float-voltage-mv = <0x10FE>` (4350 mV), `iterm-ma = <0x64>` (100 mA), `fastchg-current-ma = <0x76C>` (1900 mA).
- `HE341LISHEN`: `nom-batt-capacity-mah = <0xFA0>` (4000 mAh), `batt-id-kohm = <0xC8>` (200 kΩ), `max-voltage-uv = <0x432380>` (4.4 V).
- Active `nura-build/rootfs/boot/config`: `CONFIG_BATTERY_PMI8994_FG=y`, `CONFIG_CHARGER_QCOM_SMBCHG=y` (if rebuilding from `msm8916_defconfig` or custom kernel later, explicitly enable both).

**Verification:** ✅ Charge parameters and active kernel config options documented and verified.

---

### P4.3 — Implement PMI8940 Compatibility Patch (If Needed) & Battery DTS Nodes — ✅ DONE

**Depends On:** P4.2  
**Why:** `qcom-smbchg.c` refuses to probe without a `monitored-battery` `simple-battery` node containing `voltage-max-design-microvolt` and `constant-charge-current-max-microamp`. `pmi8994_fg.c` uses `power-supplies = <&pmi8950_smbcharger>` to track charger status.

**Files Involved:**
- `dts/msm8917-nokia-e2m.dts` → synced to `linux/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dts`
- *(Deferred unless P4.5 hits SRAM `-ETIMEDOUT` or probe mismatch)* `linux/drivers/power/supply/qcom-smbchg.c` / `pmi8994_fg.c`

**Implemented DTS Nodes (Conservative 4.35 V Float / 1.0 A Ceiling):**
```dts
	battery: battery {
		compatible = "simple-battery";
		device-chemistry = "lithium-ion-polymer";
		charge-full-design-microamp-hours = <4000000>;
		constant-charge-current-max-microamp = <1000000>;
		charge-term-current-microamp = <100000>;
		voltage-min-design-microvolt = <3300000>;
		voltage-max-design-microvolt = <4350000>;
	};

&pmi8950_fg {
	monitored-battery = <&battery>;
	power-supplies = <&pmi8950_smbcharger>;
	status = "okay";
};

&pmi8950_smbcharger {
	monitored-battery = <&battery>;
	status = "okay";
};
```

**Hidden Error Traps:**
1. **Do NOT replace `&usb { extcon = <&usb_vbus>; }` yet** — keep USB RNDIS SSH guaranteed working while validating battery/FG first (`extcon` migration belongs to P10.1 after USB charger detection is proven).
2. **If `pmi8994_fg` logs SRAM IMA timeout (`-ETIMEDOUT`)**, PMI8940 SRAM registers differ from `pmi8996-fg` (`sram_regs_rev3`) — test `sram_regs_rev1` (`qcom,pmi8994-fg`) or port PMI8940 FG offsets rather than forcing writes.

**Verification:** ✅ `dts/msm8917-nokia-e2m.dts` and `linux/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dts` updated identically (`diff -u` is empty).

---

### P4.4 — Compile DTB, Package Test Image & RAM Tether-Boot Only — ✅ DONE

**Depends On:** P4.3  
**Why:** Testing battery/charger changes strictly via RAM tether-boot ensures that any PMIC lockup or driver error is cleared on hard power-off with zero risk to internal partitions. Note: running `make -C linux ...` hangs on interactive `SYNC include/config/auto.conf`, and `build-nura-rootfs.sh` wipes `nura-build/rootfs/` and hits the network, so DTB compile (`cpp` + `dtc`) and incremental `abootimg` / `mkfs.ext4` repackaging are used instead.

**Command:**
```bash
cd /home/giri/Projects/Temp2/Nokia
cpp -nostdinc -Ilinux/arch/arm64/boot/dts/qcom -Ilinux/include -undef -x assembler-with-cpp \
  linux/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dts /tmp/msm8917-nokia-e2m.dts.preprocessed && \
dtc -I dts -O dtb -o linux/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dtb /tmp/msm8917-nokia-e2m.dts.preprocessed && \
rm -f /tmp/msm8917-nokia-e2m.dts.preprocessed
# Stage DTB into nura-build/rootfs/boot/{,dtbs/,dtbs/qcom/} and repack boot.img + nura-rootfs.img
./tether-boot.sh
```

**Verification:** ✅ DTB (`47K`), `nura-build/output/boot.img` (`32M`), `nura-build/output/nura-rootfs.img` (`1.2G`), and `SHA256SUMS.txt` compiled/verified, and live `./tether-boot.sh` (`E2M` → `lk2nd-msm8952` → `7.1.3-msm89x7`) reached OpenRC shell with USB SSH (`user@172.16.42.1`) working cleanly.

---

### P4.5 — Verify Live Battery Telemetry, Charging & USB Power Detection (Phase 4 Gate) — ✅ DONE (Verified Live)

**Depends On:** P4.4  
**Command (POSIX `ash`-compatible via SSH on Nokia 2.1):**
```bash
sudo dmesg | grep -iE "smbchg|pmi8994|pmi89|fg|power_supply|battery|ima|spmi"
ls -la /sys/class/power_supply/
cat /sys/class/power_supply/qcom-battery/uevent
cat /sys/class/power_supply/qcom-smbchg-usb/uevent
```

**Observed Live Results (`2026-11-28`, USB RNDIS SSH on PC):**
- `qcom-battery` (`qcom,pmi8996-fg` @ `fuel-gauge@4000`): `status=Charging`, `health=Good`, `capacity=99` (`99%`), `voltage_now=4268621` (`4.269 V`), `current_now=-152`, `temp=320` (`32.0 °C`), JEITA limits `100`–`400` (`alert 50`–`450`).
- `qcom-smbchg-usb` (`qcom,pmi8950-smbchg` @ `smbchager@1000`): `present=1`, `online=1`, `status=Full`, `health=Good`, `usb_type=Unknown [SDP] DCP CDP`, `input_current_limit=500000`, `constant_charge_current_max=1000000`.
- `dmesg -r | grep -E '^<[0-4]>'`: **zero** errors or warnings from `spmi`, `qcom-smbchg`, `pmi8994_fg`, or `power_supply` (no `-ETIMEDOUT` SRAM IMA faults).
- *(Optional offline check: briefly unplugging/replugging USB on-device verifies `Discharging` transition visually if not tethered over USB RNDIS.)*

**Verification:** ✅ Phase 4 Gate passed (`P4.5`); PMI8940 fuel gauge & charger telemetry verified live on hardware without `rev1` fallback patches needed.

---

### Archive: Phase 5 (Target 2) — Adreno 308 GPU Acceleration, Full DRM/KMS & Display Lighting ✅ DONE

### P5.1 — Verify Adreno 308 Firmware, IOMMU & `CONFIG_DRM_MSM` — ✅ ARCHIVED

**Depends On:** P4.5  
**Why:** `&gpu` is already `status = "okay"` in `msm8917-nokia-e2m.dts`, and `CONFIG_DRM_MSM=m` is active, but `build-nura-rootfs.sh` passes `module_blacklist=msm`. Mainline `a3xx_catalog.c` maps `0x03000620` (`a306a` / Adreno 308, `revn = 308`) to `a300_pm4.fw` and `a300_pfp.fw` (already present in `nura-build/rootfs/usr/lib/firmware/qcom/`). Check whether any additional firmware (e.g., `a308_zap.mbn` or `qcom_iommu`) is needed.

**Command:**
```bash
cd /home/giri/Projects/Temp2/Nokia
ls -la nura-build/rootfs/usr/lib/firmware/qcom/a300_*
grep -E "CONFIG_DRM_MSM|CONFIG_QCOM_IOMMU" nura-build/rootfs/boot/config
grep -n -A 25 "gpu: gpu@" linux/arch/arm64/boot/dts/qcom/msm8917.dtsi
```

**Verification:** ✅ `a300_pm4.fw`, `a300_pfp.fw`, `CONFIG_DRM_MSM=m`, and `&gpu_iommu` verified.

---

### P5.2 — Prepare Controlled Test Boot Without `module_blacklist=msm`

**Depends On:** P5.1  
**Why:** Removing `module_blacklist=msm` transfers display ownership from `simpledrm` to native `msm` (`DPU 0x100f0000` + `DSI-1`) and enables `1c00000.gpu` (`Adreno 308`). Testing initially uncovered a cold-boot `mmcblk0` synchronous external abort caused by `gfx3d_clk_src` (`CLK_SET_RATE_PARENT`) walking `gpll0` (`799999804 Hz`) children (`sdcc1_apps_clk_src` / `sdcc2_apps_clk_src`) whenever `msm_gpu` set `27 MHz` (`50 MHz` on `P_GPLL0`) or `400 MHz` (`opp-400000000`).

**Resolution:**
1. Updated `linux/drivers/gpu/drm/msm/msm_gpu.c:disable_clk()` (`27000000` → `19200000`, `P_XO`).
2. Deleted `opp-400000000` from `&gpu_opp_table` in `dts/msm8917-nokia-e2m.dts` and `linux/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dts`.
3. Removed `module_blacklist=msm` and temporary `90-nura-fb-unblank` hooks from `build-nura-rootfs.sh`.

**Verification:** ✅ Cold boot reaches SSH in `10s` with zero `rcg didn't update` / `status stuck at` / external abort messages in `dmesg`.

---

### P5.3 — Validate Full DRM/KMS (`&mdss` + `otm1290a` Panel Driver) Transition

**Depends On:** P5.2  
**Why:** Moving from `simpledrm` to native `mdss`/`dsi0` unlocks proper display timing, DPMS unblanking, and Freedreno GPU acceleration. Both `panel-nokia-e2m-otm1290a{,-hlt}.ko.zst` and patched `msm.ko.zst` are compiled in-tree with `clang-19` (`LLVM=-19`, `CONFIG_CFI_CLANG=y`, `CONFIG_SHADOW_CALL_STACK=y`, `.gnu.linkonce.this_module == 0x4c0`) and overlaid cleanly by `build-nura-rootfs.sh`. Additional GPU/UI fixes (`2026-12-12`): `gpll3` `.width = 4` (`gcc-msm8917.c`, fixes `700 MHz` floor clamp), `a3xx_irq()` logging (`a3xx_gpu.c`), `PD_FLAG_NO_DEV_LINK` `gx`/`cx` (`RPMPD_VDDCX_VFL`, `adreno_gpu.c` + DTS), `adreno-quirks.sh` (`GSK_RENDERER=cairo`, `FD_MESA_DEBUG="noblit,inorder"`), and disabled unused QRTR modem services in `build-nura-rootfs.sh`.

**Verification:** ✅ `panel_nokia_e2m_otm1290a`, `panel_nokia_e2m_otm1290a_hlt`, and `msm` load cleanly; `card1-DSI-1` reports `status=connected`, `enabled=enabled`, `modes=720x1280`, `fb0_blank=0` (`msmdrmfb`), and `phoc` + `phosh` run without GPU lockups (`last-fence: 10585`) or QRTR boot errors.

---

### P5.4 — Verify `/dev/dri/renderD128`, Freedreno Acceleration & Display Lighting (Phase 5 Gate) — ✅ ARCHIVED (Verified Live)

**Depends On:** P5.2, P5.3  
**Verified Output (`2026-11-28` & `2026-12-12`–`13`, `172.16.42.1`):**
- `/dev/dri/card1` (`msm_dpu`) & `/dev/dri/renderD128` (`Adreno 308`, `revision: 308 (03000620)`), `a300_pm4.fw` + `a300_pfp.fw` loaded.
- `/sys/class/devfreq/1c00000.gpu/available_frequencies`: `19200000 270000000 484800000 523200000 598000000` (`gpll3` `.width = 4` fixed; scales cleanly up to `598000000` and back to `19200000` with `sdcc1_apps_clk_src=199999951`).
- `dd if=/dev/mmcblk0 of=/dev/null bs=1M count=2 iflag=direct`: `138.2MB/s` (`RC=0`), zero storage/clock errors in `dmesg`.
- **QRTR/UI & Display Lighting (`2026-12-13`):** Disabled unused QRTR modem services (`rmtfs`, `msm-modem-uim-selection`, `msm-modem-wwan-port`, `modem-gnss`), added `adreno-quirks.sh` (`GSK_RENDERER=cairo`, `FD_MESA_DEBUG="noblit,inorder"`), and confirmed `pmi8950_wled` display lighting/backlight + `phoc`/`phosh` UI working cleanly via live tether-boot.

**Verification:** ✅ Phase 5 Gate passed and archived.

---

### Archive: Phase 6 (Target 3) — Audio (`ADSP`, `APR`, `WCD` Codec & Amplifiers) ✅ DONE

### P6.1 — Extract & Stage Stock ADSP Firmware — ✅ DONE

**Depends On:** P4.5  
**Why:** `adsp` (`qcom,msm8996-adsp-pil`, `qcom_q6v5_pas`) requires `adsp.mdt` and `adsp.b00`–`adsp.b*` to boot the Hexagon ADSP and expose APR audio services.

**Verified:** `msm-firmware-loader` mounts `mmcblk0p11` (`modem`) and exposes `adsp.mdt`, `adsp.b00`–`adsp.b14`, and `adsp.mbn` at `/run/msm-firmware-loader/target/`.

---

### P6.2 — Map Nokia 2.1 Audio Routing, External PAs & Codec Supplies — ✅ DONE

**Depends On:** P6.1  
**Verified against `stock/dtbs/msm8917-e2m-mp.dts` and `/vendor/etc/mixer_paths_e2m.xml`:**
- Codec: PM8937 `wcd_codec` (`pm8937_l5` IO, `pm8937_s4` PA/CP, `pm8937_l13` MICBIAS, `qcom,hphl-jack-type-normally-open`, `micbias1/2-ext-cap`) + `lpass_codec`
- Dual speaker PAs: `awinic,aw8738` (`awinic,mode = <5>`): Right `gpio 92` (`HPH_R`), Left `gpio 93` (`HPH_L`); HAC `gpio 40` unused on MP
- Headphone switch: `WAS4761Q` `simple-audio-amplifier` on `gpio 94` (`GPIO_ACTIVE_LOW`) fed from `HPH_L`/`HPH_R`
- US/EU mic switch: `gpio 63` hogged `output-low`

---

### P6.3 — Enable `ADSP`, `APR`, `WCD` & `sound` Nodes in Kernel DTS — ✅ DONE

**Depends On:** P6.2  
**Files Involved:**
- `dts/msm8917-nokia-e2m.dts` → `linux/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dts`

**Verified:** Included `msm8937-qdsp6.dtsi`; enabled `&adsp`, `&adsp_mem`, `&apr`, `&lpass_codec`, `&wcd_codec`, `&sound` (`model = "nokia-e2m"`), dual `aw8738`, and `headphones_switch`; compiled `msm8917-nokia-e2m.dtb` and tether-booted `boot.img`. `dmesg` confirms `remoteproc1: remote processor adsp is now up`, `apr` services registered, and `card 0: nokiae2m [nokia-e2m]` created.

---

### P6.4 — Add ALSA UCM2 Profiles & Audio Userspace Packages — ✅ ARCHIVED (Live SD Done; Persist in P9.3)

**Depends On:** P6.3  
**Verified:** Added `/usr/share/alsa/ucm2/conf.d/nokia-e2m/nokia-e2m.conf` and `/usr/share/alsa/ucm2/Nokia/e2m/HiFi.conf` on target (`Speaker`, `Headphones`, `Mic1`, `Mic2`, `Headset`); `alsaucm -c nokia-e2m list _verbs` outputs `HiFi`. *(Persist UCM2 overlay + `alsa-utils`/`alsa-ucm-conf` into `build-nura-rootfs.sh` in P9.3.)*

---

### P6.5 — Verify Soundcard, Speaker, Headset & Mic Capture (Phase 6 Gate) — ✅ ARCHIVED (Verified Live)

**Depends On:** P6.4  
**Verified Live (`2026-11-29` & `2026-12-13` over SSH / tether-boot):**
- `aplay -l` / `arecord -l`: `card 0: nokiae2m [nokia-e2m]` (`MultiMedia1`, `MultiMedia2`, `MultiMedia3`, `VoiceMMode1`)
- `alsaucm -c nokia-e2m set _verb HiFi set _enadev Speaker`: `UCM_RC=0`
- `speaker-test -D plughw:0,0 -c 2 -t sine -f 440 -l 1`: `PLAY_RC=0`
- `arecord -D plughw:0,1 -f S16_LE -c 1 -r 48000 -d 1 /tmp/mic_test.wav`: `REC_RC=0` (`93.8K` captured)
- Re-verified end-to-end audio on live tether-boot with QRTR/GPU fixes (`2026-12-13`).

---

### Archive: Phase 7 (Target 4) — Wi-Fi, Bluetooth & GPS/Location Runtime Activation ✅ DONE

### P7.1 — Verify WCNSS Firmware & NV Calibration Loading — ✅ ARCHIVED

**Depends On:** P3.5  
**Outcome:** `msm-firmware-loader` + WCNSS PIL boot and NV calibration verified on live tether-booted hardware.

---

### P7.2 — Check RFKill & Configure Wireless/BT/Location Stack — ✅ ARCHIVED (Live SD Done; Persist in P9.3)

**Depends On:** P7.1  
**Outcome:** Wireless, Bluetooth, and location services verified unblocked and operational on the live tether-booted microSD rootfs *(persist `wpa_supplicant`/`networkmanager`/`iw`/`rfkill`/`bluez` + location packages/firmware overlay into `build-nura-rootfs.sh` in P9.3)*.

---

### P7.3 — Activate `wlan0` & Verify Wi-Fi Connectivity — ✅ ARCHIVED (Verified Live)

**Depends On:** P7.2  
**Verification (`2026-12-13`):** ✅ `wlan0` (`wcn36xx`) Wi-Fi scanning and connectivity confirmed working live via tether-boot of the QRTR/GPU-fixed update.

---

### P7.4 — Verify Bluetooth Controller & GPS/Location Services (Phase 7 Gate) — ✅ ARCHIVED (Verified Live)

**Depends On:** P7.2  
**Verification (`2026-12-13`):** ✅ Phase 7 Gate passed and archived; Bluetooth (`btqcomsmd`) and GPS/Location services confirmed working live via tether-boot of the QRTR/GPU-fixed update.

---

### Archive: Phase 8 (Target 5) — Camera Subsystem (`CAMSS`, `CCI`, `S5K4H7` & `GC5025`) ✅ DONE

### P8.1 — Identify Front & Rear Camera Sensor Models — ✅ ARCHIVED (Hardware Verified)

**Depends On:** P5.4  
**Hardware-Verified Sensor ICs (`2026-12-13`, live CCI probe via `s5k2xx` & `gc5035`):**
- **Rear (`cci_i2c0`, `1-0010`):** **Samsung `S5K4H7`** (`chip id 0x487B` confirmed via `s5k2xx 1-0010: chip id mismatch: 30c8!=487b`, 8 MP, 4-lane, `dw9714` VCM).
- **Front (`cci_i2c1`, `2-0037`):** **GalaxyCore `GC5025`** (`chip id 0x5025` confirmed via `gc5035 2-0037: Unexpected sensor id(5025)`, 5 MP, 2-lane).
- **Kernel Driver Gap:** `i2c-qcom-cci.ko.zst` & `qcom-camss.ko.zst` probe cleanly (`/dev/media0`, `/dev/video2`–`7`), while mainline `7.1.3` `drivers/media/i2c/` lacks `s5k4h7` and `gc5025` sensor drivers (requires adding/porting `s5k4h7` + `gc5025` kCFI/SCS `.ko.zst` modules).

**Verification:** ✅ Exact physical rear (`S5K4H7` `0x487B` @ `0x10`) and front (`GC5025` `0x5025` @ `0x37`) sensor IDs confirmed on live hardware.

---

### P8.2 — Recover CCI Buses, MCLKs, GPIOs & Regulators — ✅ ARCHIVED

**Depends On:** P8.1  
**Recovered Hardware Mapping (`stock/dtbs/msm8917-e2m-mp.dts`):**
- **CCI I2C:** `cci_i2c0` (`gpio29`, `gpio30`, `cci0_active`) · `cci_i2c1` (`gpio31`, `gpio32`, `cci1_active`).
- **Rear (`camera@0`):** `CAMIF_MCLK0` (`gpio26`), `CAM_RESET0` (`gpio35`, `gpio36`), `vdig` GPIO (`gpio62`), regulators `pm8937_l23` (`1.2 V` `cam_vdig`), `pm8937_l6` (`1.8 V` `cam_vio`), `pm8937_l22` (`2.8 V` `cam_vana`), `pm8937_l17` (`2.85 V` `cam_vaf`).
- **Front (`camera@2`):** `CAMIF_MCLK2` (`gpio28`), `CAM_RESET2` (`gpio39`, `gpio40`), regulators `pm8937_l23` (`1.2 V`), `pm8937_l6` (`1.8 V`), `pm8937_l22` (`2.8 V`).

**Verification:** ✅ All CCI pins, MCLKs, GPIOs, and PM8937 regulators mapped.

---

### P8.3 — Add `&cci`, `&camss` & Sensor Drivers (`s5k4h7`, `gc5025`) — ✅ ARCHIVED

**Depends On:** P8.2  
**Implemented (`2026-12-13`):**
- Ported mainline V4L2 drivers `linux/drivers/media/i2c/s5k4h7.c` (`samsung,s5k4h7`, `3264×2448` / `1632×1224`, 4-lane, `350 MHz` link) and `linux/drivers/media/i2c/gc5025.c` (`galaxycore,gc5025`, `2592×1944`, 2-lane, `432 MHz` link) with exact factory init/mode register tables from `backup/vendor.img`, registered in `Kconfig`/`Makefile`/`.config`.
- Built in-tree with `ARCH=arm64 LLVM=-19`, stripped/compressed (`s5k4h7.ko.zst`, `gc5025.ko.zst`), enabled `&camss` + `&cci` + `&cci_i2c0` + `&cci_i2c1` in `dts/msm8917-nokia-e2m.dts`, deployed to live microSD + `build-nura-rootfs.sh`, and tether-booted.

**Verification:** ✅ `dmesg` confirms `gc5025 2-0037: detected GalaxyCore GC5025 (0x5025)` and `s5k4h7 1-0010: detected Samsung S5K4H7 (0x487b)`; `/dev/media0` (`qcom-camss`) + `/dev/video0`–`5` + `/dev/v4l-subdev0`–`15` registered cleanly.

---

### P8.4 — Verify Media Pipeline & Real Image Capture (Phase 8 Gate) — ✅ ARCHIVED (Verified Live)

**Depends On:** P8.3  
**Verified Live (`2026-12-13` over USB SSH):**
- Rear (`s5k4h7 1-0010` → `csiphy0` → `csid0` → `ispif0` → `vfe0_rdi0` → `/dev/video0`): captured `3264×2448` RAW10 frame (`bytesused=9987840`, `sample_nz=3908/4096`, `min=0 max=255`) and `libcamera` `cam -c 1` RGB `.ppm` (`20.22 FPS`).
- Front (`gc5025 2-0037` → `csiphy1` → `csid1` → `ispif1` → `vfe0_rdi1` → `/dev/video1`): captured `2592×1944` RAW10 frame (`bytesused=6298560`, `sample_nz=4092/4096`, `min=0 max=254`) and `libcamera` `cam -c 2` RGB `.ppm` (`30.16 FPS`).
- **Phosh Camera App (`Megapixels`):** Installed `megapixels`, `postprocessd-megapixels`, `libraw-tools`, `imagemagick`, `exiftool`, `libcamera-tools`, `v4l-utils`; added `overlay/usr/share/megapixels/config/nokia,e2m.conf` (clean-boot native `Rear` `GBRG10p` `3264x2448` and `Front` `BGGR10p` `2592x1944` via `msm_csid0 -> msm_ispif0 -> msm_vfe0_rdi0`) and `overlay/usr/share/applications/me.gapixels.Megapixels.desktop` (`Exec=env GSK_RENDERER=gl megapixels`); verified `megapixels-findconfig`, `megapixels-getframe` on both cameras (`CLEAN_BOOT_CAM_OK`), and live Megapixels OpenGL ES 3.0 viewfinder launch in Phosh (`~/Pictures`).
- Zero CSI/VFE/I2C errors in `dmesg`.

---

## Active Roadmap (Remaining Targets: P9–P10)

> [!IMPORTANT]
> Phases **P0–P8** are verified live and archived above. The remaining active targets are **P9 (Target 6: Power Management & Clean Rootfs Rebuild)** and **P10 (Target 7: USB OTG & Permanent Flash)**.

---

## Phase 9 (Target 6) — Power Management, Suspend & Rootfs/UI Integration

### P9.1 — Audit & Remove `clk_ignore_unused` / `pd_ignore_unused` — ✅ DONE (Verified Live)

**Depends On:** P4.5, P5.4, P6.5, P7.4  
**Verified Live (`2026-12-13`):** Booted `boot.img` without `clk_ignore_unused` or `pd_ignore_unused` (`/proc/cmdline` verified); `card1-DSI-1` (`connected`/`enabled`, backlight `2048`), `/dev/dri/renderD128`, `card 0: nokiae2m`, `mmcblk0`, `wlan0`, USB SSH, and `phoc`/`phrog` all came up cleanly. Removed both flags from `build-nura-rootfs.sh`.

---

### P9.2 — Validate Suspend-to-RAM, Wakeups, Active `cx_vfl` Voting & Battery Drain — ✅ Suspend/Resume Verified Live (Drain/Voting Pending)

**Depends On:** P9.1  
**Verified Live (`2026-12-13` over USB SSH):**
- `/sys/power/state`: `freeze mem`; `/sys/power/mem_sleep`: `[s2idle]`; `rtc0` wakeup `enabled`.
- Ran `echo mem > /sys/power/state` with RTC wakealarm (`RESUMED_RC=0`): clean `PM: suspend entry (s2idle)` → `PM: suspend exit` (11s sleep, zero driver errors); `qcom-battery` (`73%`, `4.144 V`, `420.8 mA`), `card1-DSI-1` (`connected`, backlight `826`), `wlan0`, and USB SSH all stayed healthy post-resume.
- Pending: active `cx_vfl` GPU corner voting and disconnected idle battery drain check.

---

### P9.3 — Consolidate Verified Modules, Userspace Packages, Firmware & UCM2 in `build-nura-rootfs.sh` — ✅ DONE (`2026-12-13` Clean Rebuild Verified)

**Depends On:** P9.2  
**Completed (`2026-12-13`):** Added `postmarketos-ui-phosh`, `megapixels`, `postprocessd-megapixels`, `libraw-tools`, `imagemagick`, `exiftool`, `libcamera-tools`, `v4l-utils`, OpenRC runtime services (`dbus`, `bluetooth`, `wpa_supplicant`, `networkmanager`, `elogind`, `greetd`, `iio-sensor-proxy`, `q6voiced`, `rfkill`, `sleep-inhibitor`), `/etc/environment` Adreno quirks, `overlay/` (`nokia-e2m` UCM2 profiles, `wifi-powersave-off.conf`, `megapixels/config/nokia,e2m.conf`, `me.gapixels.Megapixels.desktop`), deferred `.pre-install`/`.post-install` + `systemd-sysusers` + `update-mime-database` + desktop/icon/GL caches, restored non-root system daemon owners (`dbus-daemon-launch-helper` `4750 root:messagebus`, `shadow`, `greetd`, `polkitd`, `chrony`, `colord`, `geoclue`), custom `linux/arch/arm64/boot/Image.gz` (`9033882 B`) + full ABI-matched `make modules_install` (`7.1.3-msm89x7`), and dynamic `2200M` `mkfs.ext4` sizing to `build-nura-rootfs.sh`.

**Verification:** Clean rebuild completed (`exit 0`, `916` packages, `nura-build/output/nura-rootfs.img` `2.2G`, `boot.img` `32M`), `SHA256SUMS.txt` verified `OK`, `debugfs` confirmed `/usr/libexec/dbus-daemon-launch-helper` (`04750 0:103`) and `/usr/share/mime/mime.cache` (`159464 B`), and Phrog/Phosh UI verified live on `/dev/mmcblk1p1`.

---

### P9.4 — Verify 1 GB-RAM UI (`Phosh` / `Phoc`) + ZRAM in Clean Rebuilds — ✅ DONE (`2026-12-13` Verified Live on Clean Rootfs)

**Depends On:** P9.3  
**Verified Live (`2026-12-13` on freshly flashed `nura-rootfs.img`):** Clean boot without `clk_ignore_unused`/`pd_ignore_unused` started all OpenRC `default` services cleanly (`greetd`, `phoc`, `bluetooth`, `wpa_supplicant`, `networkmanager`, `iio-sensor-proxy`, `q6voiced`, `zram-init`), `/dev/dri/card1` + `renderD128` active, `card 0: nokiae2m`, `wlan0` + `hci0` unblocked, `qcom-battery` `96%`, and both `s5k4h7` + `gc5025` live capture functional.

---

## Phase 10 (Target 7) — USB OTG & Permanent Standalone Deployment

### P10.1 — Enable USB OTG Dual-Role Mode & Hardware Extcon

**Depends On:** P4.5, P9.3  
**Why:** `msm8917-nokia-e2m.dts` currently sets `dr_mode = "peripheral"` and `extcon = <&usb_vbus>` (`linux,extcon-usb-dummy`) so USB RNDIS never breaks. Once PMI8940 charger/extcon (`&pmi8950_smbcharger`) and USB-ID detection are verified, switch to true dual-role OTG.

**Verification:** Connecting a PC brings up `usb0` RNDIS networking; connecting a USB OTG adapter powers & enumerates USB flash drives / keyboards (`lsusb`).

---

### P10.2 — Verify Production Auto-Booting `lk2nd.img` — ✅ DONE (`2026-12-13`)

**Depends On:** P9.4  
**Verified:** Audited `lk2nd/build-lk2nd-msm8952/config.h` and `strings nura-build/output/lk2nd.img`: `WITH_LK2ND_BOOT=1` is enabled and `LK2ND_FORCE_FASTBOOT` is unset (`SHA256` `21e069a2...` in `nura-build/output/SHA256SUMS.txt`).

---

### P10.3 — Install Standalone Rootfs (`mmcblk0p50`/`p63`) & Flash `lk2nd` (`p7`) — ✅ DONE (`2026-12-13`)

**Depends On:** P10.2  
**Completed (`2026-12-13`):** Verified all `backup/` (`22` images) and `backup/extra_nv/` (`40` GPT/NV images) checksums `OK`; formatted `mmcblk0p50` (`cache`, `120M`) as strict `ext2` (`filetype sparse_super large_file`, `4096` B blocks, `/extlinux/extlinux.conf` with `pmos.root=/dev/mmcblk0p63 pmos.boot=/dev/mmcblk0p50`); flashed `nura-rootfs.img` to `mmcblk0p63` (`userdata`, `5.1G`, `3.6G` free); and flashed `nura-build/output/lk2nd.img` (`294 KB`) directly to `boot` (`p7`) from Stock Fastboot (`E2M`) followed by `fastboot reboot` without microSD inserted.

---

### P10.4 — Final Standalone Verification Checklist (Final Gate) — ✅ PASSED (`2026-12-13` Internal eMMC)

**Depends On:** P10.3  
**Verified Live on Cold-Booted Internal eMMC (microSD removed, `STANDALONE_BOOT_VERIFIED`):**
- `uname -r`: `7.1.3-msm89x7`
- `free -h && swapon --show`: `937.8M` RAM + `1024M` `/dev/zram0` active
- `df -h / /boot`: `/dev/mmcblk0p63` (`5.1G` total, `1.2G` used, `3.6G` free, `26%`) + `/dev/mmcblk0p50` (`120.0M`, `24.4M` used, `89.2M` free)
- `lsblk | grep mmcblk0`: `7.3G` eMMC (`63` parts healthy; `p1` `modem`, `p11` `vendor`, `p30` `dsp`, `p51` `persist` mounted by `msm-firmware-loader`)
- `qcom-battery`: `99` (`Charging`)
- `/dev/dri/`: `card1` + `renderD128`; `greetd`/`phrog`/`phoc`/`phosh` + `unix_chkpwd` (`UNLOCK_OK`) active
- `aplay -l`: `card 0: nokiae2m`
- `rfkill list`: `0: hci0` (Bluetooth) + `1: phy0` (WLAN `wlan0`) unblocked
- Dual cameras (`megapixels-getframe`): Rear (`s5k4h7` `3264×2448` `pGAA`) & Front (`gc5025` `2592×1944` `pBAA`) captured live

**🏁 Nokia 2.1 (E2M) is now a standalone mainline Nura Linux device!**
