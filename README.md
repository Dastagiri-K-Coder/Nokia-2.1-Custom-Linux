# Nokia 2.1 (E2M / Dynamo2) Custom Linux

Mainline Linux kernel port, secondary bootloader (`lk2nd`), and postmarketOS / Nura distribution for the **Nokia 2.1** (`E2M` / Dynamo2).

---

## Device Specifications

| Component | Hardware Specification |
| :--- | :--- |
| **SoC** | Qualcomm Snapdragon 425 (MSM8917) Quad-Core ARM Cortex-A53 @ 1.4 GHz |
| **GPU** | Qualcomm Adreno 308 (`renderD128`, `03000620`, `598 MHz` max) |
| **RAM** | 1 GB LPDDR3 (`950.3 MiB` usable + `1024 MiB` `zstd` ZRAM swap) |
| **Internal Storage** | 8 GB eMMC (`mmc0` / `7824900.mmc` — HS200, `mmcblk0p50` `/boot` `120M` `ext2` + `mmcblk0p63` `/` `5.1G` standalone) |
| **External Storage** | MicroSD slot (`mmc1` / `7864900.mmc` — optional rescue/storage; not required for standalone boot) |
| **Display & Lighting** | Truly OTM1290A 720×1280 MIPI DSI (`msm` DRM/KMS + `pmi8950_wled` backlight) |
| **Touchscreen** | FocalTech FT5x06 (`ft5426`) on `blsp1_i2c3` (`0x38`) |
| **Audio** | Hexagon ADSP + APR + `wcd_codec` + dual `aw8738` PAs + `WAS4761Q` HP switch |
| **Wireless & Location** | Qualcomm WCN3620 (`wcn36xx` Wi-Fi `wlan0` / `btqcomsmd` Bluetooth) + GPS/Location |
| **Camera** | Rear Samsung `S5K4H7` (`0x487b`, 8 MP) + Front GalaxyCore `GC5025` (`0x5025`, 5 MP) via `qcom-camss` |
| **Console UART** | `blsp1_uart2` (`78b0000.serial` / `ttyMSM0`, `115200`) |
| **USB Networking** | ChipIdea `ci_hdrc.0` (`usb0` @ `172.16.42.1`, SSH `user@172.16.42.1` / `147147`) |
| **PMIC & Battery** | Qualcomm PM8937 + PMI8940 (`pmi8950_smbcharger` + `pmi8950_fg` + `simple-battery`) |
| **UI** | Phosh / Phoc (`GSK_RENDERER=cairo`, `FD_MESA_DEBUG="noblit,inorder"`) |

---

## Repository Structure

```
├── archive/                               # Preserved reference panels and hardware notes
├── build-nura-rootfs.sh                   # Rootless postmarketOS / Nura rootfs build script (Alpine/proot)
├── Current Project Repo Structure Guide.md # Complete repository architecture map
├── dts/                                   # Root-level working copies of kernel & lk2nd DTS
├── Granular Task.md                       # Dependency-tracked task list (P0–P7 archived; P8–P10 active)
├── Implementation Plan.md                 # Mainline port architecture & active roadmap (P8–P10)
├── linux/                                 # Mainline Linux kernel tree (7.1.3-msm89x7) with Nokia 2.1 DTS & GPU/clock fixes
├── linux-panel-drivers/                   # Downstream-to-mainline panel driver generator tooling
├── lk2nd/                                 # Secondary Little Kernel bootloader with Nokia 2.1 board file
| ├── Memory.md                              # Canonical low-token project memory & chronological log
├── Nokia2.1_Partiton_Details.md           # Internal eMMC 63-partition GPT blueprint & standalone flashing guide
├── Nokia.txt                              # Hardware logs, partition mappings, and fastboot details
├── nura-build/                            # Build workspace and boot image packaging
├── poweroff.sh                            # Safe power-off automation helper script
├── stock/                                 # Decompiled official Nokia stock device tree sources & DTBs
├── tether-boot.sh                         # Two-stage RAM tether-boot runner
└── tools/                                 # DTB extraction and analysis helper scripts
```

---

## Key Hardware Ports & Configurations

### 1. Mainline Device Tree
- **Kernel DTS**: `linux/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dts`
- **lk2nd DTS**: `lk2nd/lk2nd/device/dts/msm8952/msm8917-nokia-e2m.dts`

### 2. Display & GPU Architecture
- Native `msm` DRM/KMS (`&mdss` + `&mdss_dsi0`) drives the Truly `OTM1290A` (`720×1280`) panel via `panel-nokia-e2m-otm1290a{,-hlt}.ko.zst` with `&pmi8950_wled` backlight/display lighting control.
- Adreno 308 (`/dev/dri/renderD128`, `03000620`) scales up to `598 MHz` (`gpll3` `.width = 4`), avoids `gpll0` clock-walk external aborts (`msm_gpu.c:disable_clk()` → `19.2 MHz`), and uses `gx`/`cx_vfl` `PD_FLAG_NO_DEV_LINK` + `adreno-quirks.sh` (`GSK_RENDERER=cairo`, `FD_MESA_DEBUG="noblit,inorder"`) for stable Phosh/Phoc compositing.
- `lk2nd` continues to provide initial boot splash handoff (`0x90001000`, `lk2nd.pass-simplefb`) until `msm` takes over KMS.

### 3. Storage Considerations
- Upstream `sdhci-msm` requires HS200 / standard high-speed mode without HS400 on MSM8917 eMMC.
- The external microSD slot (`mmc1`) supports clean UHS-I operation.

---

## Building and Flashing

### 1. Build lk2nd
```bash
cd lk2nd
make TOOLCHAIN_PREFIX=arm-none-eabi- lk2nd-msm8952
```

### 2. Compile Device Tree Binary
```bash
cpp -nostdinc -Ilinux/arch/arm64/boot/dts/qcom -Ilinux/include -undef -x assembler-with-cpp \
    linux/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dts /tmp/msm8917-nokia-e2m.dts.preprocessed
dtc -I dts -O dtb -o nura-build/rootfs/boot/msm8917-nokia-e2m.dtb /tmp/msm8917-nokia-e2m.dts.preprocessed
```

### 3. Tether-Boot Mainline Linux (Safe RAM Boot)
```bash
./tether-boot.sh
# Connect over USB SSH once booted:
ssh user@172.16.42.1   # password: 147147
```
