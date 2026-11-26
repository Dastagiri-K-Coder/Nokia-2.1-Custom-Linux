# Nokia 2.1 (E2M / Dynamo2) Custom Linux

Mainline Linux kernel port, secondary bootloader (`lk2nd`), and postmarketOS / Nura distribution for the **Nokia 2.1** (`E2M` / Dynamo2).

---

## Device Specifications

| Component | Hardware Specification |
| :--- | :--- |
| **SoC** | Qualcomm Snapdragon 425 (MSM8917) Quad-Core ARM Cortex-A53 @ 1.4 GHz |
| **GPU** | Qualcomm Adreno 308 |
| **RAM** | 1 GB LPDDR3 (`950.3 MiB` usable + `1024 MiB` ZRAM swap) |
| **Internal Storage** | 8 GB eMMC (`mmc0` / `7824900.mmc` — HS200, `mmcblk0p1`–`p63`) |
| **External Storage** | MicroSD slot (`mmc1` / `7864900.mmc` — `mmcblk1p1`, `pmOS_root`) |
| **Display Panel** | Truly OTM1290A 720×1280 24bpp MIPI DSI Video Mode (`simpledrm` @ `0x90001000`) |
| **Touchscreen** | FocalTech FT5x06 (`ft5426`) on `blsp1_i2c3` (`0x38`) |
| **Wireless** | Qualcomm WCN3620 (`wcnss` + `wcn36xx` Wi-Fi `wlan0` / `btqcomsmd` Bluetooth) |
| **Console UART** | `blsp1_uart2` (`78b0000.serial` / `ttyMSM0`, `115200`) |
| **USB Networking** | ChipIdea `ci_hdrc.0` (`usb0` @ `172.16.42.1`, SSH `user@172.16.42.1` / `147147`) |
| **PMIC** | Qualcomm PM8937 + PMI8940 |

---

## Repository Structure

```
├── archive/               # Preserved reference panels and hardware notes
├── build-nura-rootfs.sh   # Rootless postmarketOS / Nura rootfs build script (Alpine/proot)
├── Granular Task.md       # Development task roadmap and milestone log
├── Implementation Plan.md # Mainline port architecture and hardware bringing-up plan
├── linux/                 # Mainline Linux kernel tree (msm89x7) with Nokia 2.1 DTS
├── linux-panel-drivers/   # Downstream-to-mainline panel driver generator tooling
├── lk2nd/                 # Secondary Little Kernel bootloader with Nokia 2.1 board file
├── Nokia.txt              # Hardware logs, partition mappings, and fastboot details
├── nura-build/            # Build workspace and boot image packaging
├── poweroff.sh            # Safe power-off automation helper script
├── stock/                 # Decompiled official Nokia stock device tree sources & DTBs
└── tools/                 # DTB extraction and analysis helper scripts
```

---

## Key Hardware Ports & Configurations

### 1. Mainline Device Tree
- **Kernel DTS**: `linux/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dts`
- **lk2nd DTS**: `lk2nd/lk2nd/device/dts/msm8952/msm8917-nokia-e2m.dts`

### 2. Display Driver Architecture
The device utilizes continuous splash handoff via `simpledrm` on the pre-initialized Little Kernel framebuffer:
- Address: `0x90001000` (720×1280, 24bpp `r8g8b8`, 2700 KiB)
- Command line arguments: `lk2nd.pass-simplefb console=tty0`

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
