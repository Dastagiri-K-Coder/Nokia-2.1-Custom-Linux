# 📱 Nokia 2.1 (`E2M`) — Internal eMMC Partition Map & Nura Linux Migration Blueprint

> [!NOTE]
> **Hardware-Verified Ground Truth (`2026-12-13`):** Every sector number, `PARTNAME`, `PARTUUID`, size, and filesystem below was extracted live from `/dev/mmcblk0` on the Nokia 2.1 (`E2M`) and verified against [`./backup/`](./backup/), [`recovery.fstab`](./stock/twrp_device_fih_E2M/recovery.fstab), [`lk2nd/lk2nd/boot/`](./lk2nd/lk2nd/boot/), [`Updating Nura Linux.md`](./Updating%20Nura%20Linux.md), and [`Android Storage Overview.md`](./Android%20Storage%20Overview.md).

---

## 1. Visual Overview at a Glance (`7.28 GiB` eMMC)

| Metric | Live Hardware Value |
| :--- | :--- |
| **Physical Storage** | `/dev/mmcblk0` (`sdhci_msm 7824900.mmc`, HS200) |
| **Total Capacity** | `7.28 GiB` (`7,818,182,656 B` / `15,269,888` sectors × `512 B`) |
| **Partition Table** | `GPT` · `PTUUID`: `98101b32-bbe2-4bf2-a06e-2bb33d000c20` · `63` partitions (`p1`–`p63`) |
| **Hardware Boot Areas** | `mmcblk0boot0` (`4 MiB`), `mmcblk0boot1` (`4 MiB`) — 🔒 *Hardware-locked, do not touch* |
| **Nura Target Slots** | `p7 boot` (`lk2nd`) + `p50 cache` (`/boot`, `128 MiB`) + `p63 userdata` (`/`, `5.21 GiB`) |
| **Post-Boot Reclaim** | `p10 system` (`1.3 GiB`) + `p11 vendor` (`320 MiB`) → **`6.83 GiB` total usable Linux space** |

### Storage Allocation Chart (Major Partitions)

```mermaid
xychart-beta
    title "Nokia 2.1 Internal eMMC Space Distribution (MiB)"
    x-axis ["p63 userdata", "p10 system", "p11 vendor", "p50 cache", "p1 modem", "p42 ftmlog", "p51 persist", "p45 hidden", "p8 recovery", "p57 mdtp", "p7 boot", "p30 dsp"]
    y-axis "Size (MiB)" 0 --> 5500
    bar [5334, 1331, 320, 128, 84, 32, 28, 26, 24, 24, 16, 16]
```

### Physical Layout Strip (Sector `4,096` → `15,269,854`)

```text
┌─────────┬──────────────┬───────────┬─────────────┬───────────┬──────────┬──────────┬──────────┬───────────────────────────────────┐
│  p1     │  p2..p6      │  p7       │  p8..p9     │  p10      │  p11     │ p12..p49 │  p50     │  p51..p62  │  p63                  │
│ modem   │ DDR/fsg/sec/ │   boot    │  recovery/  │  system   │  vendor  │  SBL/RPM │  cache   │ persist/NV │       userdata        │
│ 84 MiB  │ aboot (+bak) │  16 MiB   │  devinfo    │  1.3 GiB  │  320 MiB │  TZ/IMEI │ 128 MiB  │  mcfg/dp   │       5.21 GiB        │
│   🟡    │      🔴      │    🟢     │   🟢 / 🔴   │    🟢     │    🟢    │  🔴 / 🟡 │    🟢    │   🔴 / 🟡  │          🟢           │
└─────────┴──────────────┴───────────┴─────────────┴───────────┴──────────┴──────────┴──────────┴───────────────────────────────────┘
  Preserve   NEVER TOUCH   Flash       Keep/TWRP    Keep/Android  Keep      NEVER     Nura /boot   NEVER TOUCH    Nura / (Rootfs)
  Firmware                 lk2nd.img                or Extra                TOUCH     pmOS_boot                  pmOS_root (5.21G)
```

---

## 2. Six-Zone Summary (For Humans & Agents)

Instead of parsing 63 partitions from scratch, treat Nokia 2.1's eMMC as **6 functional zones**:

| Zone | Partitions | Combined Size | Nura Migration Action | Risk If Altered |
| :--- | :--- | ---: | :--- | :--- |
| **Zone 1 · Boot Chain & TEE** | `p2`, `p4`, `p5`–`p6`, `p9`, `p12`–`p18`, `p20`, `p22`–`p29`, `p60`–`p62` | `~14 MiB` | 🔴 **PRESERVE 100%** | Permanent **EDL hard-brick** |
| **Zone 2 · Radio, IMEI & Calibration** | `p3`, `p19`, `p31`–`p35`, `p37`–`p39`, `p47`–`p48`, `p51`, `p57` | `~66 MiB` | 🔴 **PRESERVE 100%** | Permanent **IMEI / Wi-Fi / MAC / RF loss** |
| **Zone 3 · Qualcomm Firmware Blobs** | `p1` (`modem`), `p21` (`splash`), `p30` (`dsp`), `p44`, `p59` | `~116 MiB` | 🟡 **KEEP INTACT** | Breaks `msm-firmware-loader` (Wi-Fi/ADSP/GPU) |
| **Zone 4 · FIH OEM & Android Misc** | `p36`, `p40`–`p43`, `p45`–`p46`, `p49`, `p52`–`p56`, `p58` | `~97 MiB` | 🟡 **KEEP INTACT** | Harmless to keep; saves OEM factory metadata |
| **Zone 5 · Android OS (Post-Boot Reclaim)** | `p8` (`recovery`), `p10` (`system`), `p11` (`vendor`) | `~1.66 GiB` | 🟢 **KEEP FIRST → RECLAIM `1.62 GiB` LATER** | Keep during initial bring-up; after standalone boot, format as `/home/user` + `/var/cache` or LVM (`+1.62 GiB`) |
| **Zone 6 · Nura Linux Core Slots** | `p7` (`boot`), `p50` (`cache`), `p63` (`userdata`) | `~5.35 GiB` | 🚀 **INSTALL NURA HERE (`/` + `/boot`)** | **Zero GPT edits** · All apps, libs & packages go to `p63` (`/`, **`~3.9 GiB` free**) |

---

## 3. Android vs Nura Linux: What Changes & How It Boots

### A. Side-by-Side Architecture Transformation

```mermaid
flowchart LR
    subgraph STOCK["📦 Stock Android Layout (Original)"]
        S1["p5 aboot (Stock LK)"]
        S2["p7 boot (Android boot.img)"]
        S3["p50 cache (OTA Cache 128 MiB)"]
        S4["p63 userdata (F2FS /data 5.21 GiB)"]
        S5["p10 system + p11 vendor (1.62 GiB)"]
        S6["p1/p30/p51 Blobs & Radio NV"]
    end

    subgraph NURA["🐧 Nura Linux Permanent Layout (Zero GPT Edits)"]
        N1["p5 aboot (UNCHANGED Stage-3 LK)"]
        N2["p7 boot (Production lk2nd.img 295 KiB)"]
        N3["p50 cache (/boot ext4: /extlinux/extlinux.conf + vmlinuz + dtb)"]
        N4["p63 userdata (/ Nura Alpine + Phosh + Megapixels 5.21 GiB)"]
        N5["p10 system + p11 vendor (Kept Intact for Android Rollback)"]
        N6["p1/p30/p51 Blobs & Radio NV (UNCHANGED)"]
    end

    S1 -- "Unchanged" --> N1
    S2 -- "Flash lk2nd" --> N2
    S3 -- "Format pmOS_boot" --> N3
    S4 -- "Flash nura-rootfs" --> N4
    S5 -- "Optional Keep" --> N5
    S6 -- "Unchanged" --> N6
```

### B. Exact Cold-Boot & Recovery Sequence (`lk2nd` Source-Verified)

Per [`lk2nd/lk2nd/boot/boot.c`](./lk2nd/lk2nd/boot/boot.c) and [`lk2nd/lk2nd/boot/extlinux.c`](./lk2nd/lk2nd/boot/extlinux.c):

```mermaid
sequenceDiagram
    autonumber
    participant HW as Power / BootROM / sbl1
    participant LK as p5 aboot (Stock LK)
    participant LK2 as p7 boot (Production lk2nd)
    participant P50 as p50 cache (/boot ext4)
    participant P63 as p63 userdata (/ Rootfs)

    HW->>LK: Verified boot chain (p22 -> p26 -> p24 -> p5)
    LK->>LK2: Loads p7 (boot) automatically
    alt Holding Vol Down
        LK2-->>HW: Enters lk2nd Fastboot Recovery (USB)
    else Normal Cold Power-On
        LK2->>LK2: lk2nd_scan_devices() checks mmcblk0 ext2/ext4 parts >= 16 MiB
        LK2->>P50: Mounts p50, opens /extlinux/extlinux.conf (partition root!)
        P50-->>LK2: Supplies /vmlinuz + /initramfs + /dtbs/qcom/msm8917-nokia-e2m.dtb
        LK2->>P63: Boots Linux with root=PARTUUID=0000003f-0000-0000-0000-000000000000
        P63->>P50: Mounts p50 at /boot via /etc/fstab
        P63-->>HW: Starts OpenRC -> Greetd/Phrog -> Phosh UI
    end
```

> [!IMPORTANT]
> **Where Every Package, App, Library & User File Goes (`p63` vs `p50`):**
> - **`p63 userdata` (`5.21 GiB`, mounted as `/`):** Holds the **entire Nura Linux OS** — every `apk` package, Phosh/Megapixels app, Flatpak/Python/Node runtime, shared library (`/usr/lib`), kernel module (`/usr/lib/modules`), config (`/etc`), and `/home/user` (`~1.3 GiB` base OS → **`~3.9 GiB` free** immediately for software!).
> - **`p50 cache` (`128 MiB`, mounted as `/boot`):** Holds **only** boot images (`vmlinuz`, `initramfs`, `.dtb`, `extlinux.conf`, `~25 MiB` used). It never fills from normal app installations.
> - **Four Technical Traps Caught by Auditing `lk2nd` Source:**
>   1. `lk2nd` reads **`/extlinux/extlinux.conf` at the partition root (`extlinux.c:675`)**, NOT `/boot/extlinux/extlinux.conf` — formatting `p50` as dedicated `/boot` makes both `lk2nd` and Linux paths agree.
>   2. Use **`pmos.root=/dev/mmcblk0p63 pmos.boot=/dev/mmcblk0p50`** in `extlinux.conf` (`postmarketos-initramfs` parses `pmos.root=`, not `root=`) so an inserted microSD card (`mmcblk1p1`) never hijacks root mount.
>   3. Format `p50` (`/boot`) as **`mkfs.ext2 -b 4096`** (`lk2nd`'s `lib/fs/ext2` driver rejects `ext4` extents!) and `p63` (`/`) with **`-O ^metadata_csum,^64bit`**, dropping `pmos.stowaway`, `clk_ignore_unused`, and `pd_ignore_unused`.
>   4. Rebuild **`lk2nd-prod.img`** without `LK2ND_FORCE_FASTBOOT=1` so cold power-on boots automatically.

---

## 4. Backup Status & Pre-Flash Safety Gate

> [!CAUTION]
> **Golden Rules Before Touching `/dev/mmcblk0`:**
> - **NEVER** modify, delete, resize, or reorder GPT entries (`fdisk` / `parted` / `gdisk`) on `mmcblk0`.
> - **NEVER** write to any 🔴 partition (`sbl1`, `rpm`, `tz`, `devcfg`, `aboot`, `DDR`, `sec`, `devinfo`, `modemst1/2`, `fsg`, `fsc`, `persist`, `rf_nv`, `deviceinfo`, `hwcfg`).
> - **KEEP** your working microSD card (`/dev/mmcblk1p1`) untouched until internal eMMC cold boot is verified!

### Current `./backup/` Inventory vs Remaining Gaps

| Category | Status | Location / Action |
| :--- | :---: | :--- |
| Primary Bootloader & TEE (`aboot`, `sbl1`, `rpm`, `tz`, `devcfg`, `cmnlib*`, `keymaster`) | ✅ **Backed Up** | `./backup/` (`sha256sums.txt` verified) |
| Active EFS & Baseband (`modemst1`, `modemst2`, `fsg`, `fsc`, `persist`, `modem`, `dsp`) | ✅ **Backed Up** | `./backup/` (`sha256sums.txt` verified) |
| Stock Android OS (`boot`, `stock_boot_full`, `recovery`, `splash`, `system`, `vendor`) | ✅ **Backed Up** | `./backup/` (`1.9 GiB` total) |
| **Raw GPT Tables + `mmcblk0boot0/1` + FIH NV (`rf_nv`, `hwcfg`, `deviceinfo`, `DDR`, `devinfo`)** | ✅ **Backed Up (`40` files)** | Saved & verified in `./backup/extra_nv/` (`84 MiB`, `sha256sums.txt` all `OK`) |

<details>
<summary><b>📋 Click to expand: One-Shot Pre-Flash Backup Script (Run Over MicroSD SSH Before Flashing)</b></summary>

```bash
mkdir -p /home/giri/Projects/Temp2/Nokia/backup/extra_nv
ssh -i /tmp/nokia_key user@172.16.42.1 "echo 147147 | sudo -S sh -c '
  mkdir -p /tmp/nvbak
  dd if=/dev/mmcblk0 of=/tmp/nvbak/gpt_primary_2048s.bin bs=512 count=2048 status=none
  dd if=/dev/mmcblk0 of=/tmp/nvbak/gpt_backup_last64s.bin bs=512 skip=$((15269888-64)) count=64 status=none
  for p in 2 4 6 9 12 14 16 18 20 23 25 27 29 33 34 35 37 38 39 40 41 47 48 52 53 54 57 59; do
    name=\$(cat /sys/block/mmcblk0/mmcblk0p\$p/uevent | sed -n \"s/^PARTNAME=//p\")
    dd if=/dev/mmcblk0p\$p of=/tmp/nvbak/p\${p}_\${name}.img bs=4096 status=none
  done
  dd if=/dev/mmcblk0boot0 of=/tmp/nvbak/mmcblk0boot0.img bs=4096 status=none
  dd if=/dev/mmcblk0boot1 of=/tmp/nvbak/mmcblk0boot1.img bs=4096 status=none
  tar czf /tmp/extra_nv.tar.gz -C /tmp/nvbak . && rm -rf /tmp/nvbak
'"
scp -i /tmp/nokia_key user@172.16.42.1:/tmp/extra_nv.tar.gz /home/giri/Projects/Temp2/Nokia/backup/extra_nv/
tar xzf /home/giri/Projects/Temp2/Nokia/backup/extra_nv/extra_nv.tar.gz -C /home/giri/Projects/Temp2/Nokia/backup/extra_nv/
(cd /home/giri/Projects/Temp2/Nokia/backup/extra_nv && sha256sum *.img *.bin > sha256sums.txt)
```

</details>

---

## 5. Step-by-Step Internal Flashing Pipeline

```mermaid
stateDiagram-v2
    [*] --> BackupExtraNV: Step 1 · Save GPT & FIH NV
    BackupExtraNV --> BuildProdLK2ND: Step 2 · Build non-fastboot lk2nd.img
    BuildProdLK2ND --> PrepBootRootfs: Step 3 · Write p50 /boot & p63 / over SSH
    PrepBootRootfs --> RamDryRun: Step 4 · RAM boot prod lk2nd (SD removed)
    RamDryRun --> FlashBootPart: Verified OK · fastboot flash boot lk2nd-prod.img
    FlashBootPart --> StandaloneLive: Step 5 · Unplug USB & Cold Boot Nura!
```

- [x] **Phase 0 · Complete Extra Backup:** Saved `40` files (`84 MiB`) to `backup/extra_nv/` (`sha256sums.txt` all `OK`).
- [ ] **Phase 1 · Optional MicroSD Prerequisites:** Verify `cx_vfl` / idle battery drain (`P9.2`) and USB OTG (`P10.1`).
- [x] **Phase 2 · Verify Auto-Booting `lk2nd.img`:** Confirmed `nura-build/output/lk2nd.img` (`295 KiB`, `SHA256` `21e069a2...`) has `WITH_LK2ND_BOOT 1` and zero `LK2ND_FORCE_FASTBOOT`.
- [x] **Phase 3 · Populate `p50` (`/boot` `ext2`) & `p63` (`/` `5.1 GiB`):** Formatted `mmcblk0p50` strictly `mkfs.ext2 -F -b 4096 -O ^ext_attr,^resize_inode,^dir_index,^extra_isize,sparse_super,large_file,filetype` (`lk2nd` `ext2.c:163` `ro_compat` rule), flashed `nura-rootfs.img` to `mmcblk0p63` (`3.6G` free), wrote `/extlinux/extlinux.conf` (`pmos.root=/dev/mmcblk0p63 pmos.boot=/dev/mmcblk0p50`), and set `/etc/fstab`.
- [x] **Phase 4 · RAM Dry-Run Proof (`EMMC_FULL_VERIFY_OK`):** RAM-booted `lk2nd.img` → auto-booted `mmcblk0p50` + `mmcblk0p63` (`5.1G`, `25%` used) into Phosh with all services, GPU, audio, Wi-Fi, BT, battery, and dual cameras verified live.
- [x] **Phase 5 · Permanent Cutover (`p7`) + Standalone Cold Boot Verified (`2026-12-13`):**
  ```bash
  fastboot flash boot /home/giri/Projects/Temp2/Nokia/nura-build/output/lk2nd.img
  fastboot reboot
  ```
  MicroSD removed; phone auto-booted standalone from Stock `aboot` (`p5`) → flashed `lk2nd` (`p7`) → `mmcblk0p50` (`/boot` `ext2`, `89.2M` free) → `mmcblk0p63` (`/` `5.1G`, `3.6G` free, `26%` used) into Phosh with all OpenRC services, GPU, audio, Wi-Fi, Bluetooth, lockscreen unlock (`unix_chkpwd`), battery (`99%`), and dual cameras verified live (`STANDALONE_BOOT_VERIFIED`).

---

## 6. Ongoing SSH Maintenance & Emergency Android Rollback

Per [`Updating Nura Linux.md`](./Updating%20Nura%20Linux.md), once installed internally you **never need to re-flash** for updates:

| Maintenance Level | Target | How to Update / Recover | Reboot Needed? |
| :--- | :--- | :--- | :---: |
| **Level 1 · Apps & Packages** | `mmcblk0p63` (`/`) | `sudo apk update && sudo apk add/upgrade ...` over SSH | No *(app restart)* |
| **Level 2 · Configs & UI** | `mmcblk0p63` (`/`) | Edit `/etc/`, Phosh, UCM2, Megapixels configs over SSH | No *(service restart)* |
| **Level 3 · Kernel / DTB / Modules** | `p50` (`/boot`) + `p63` | Keep fallback entry in `/boot/extlinux/extlinux.conf`; push new `vmlinuz`/`.dtb`/modules via `scp` | Yes |
| **Level 4 · Recovery / Android Revert** | `p7` (`boot`) | Hold `Power + Vol Down` → Fastboot → `fastboot flash boot backup/stock_boot_full.img` | Yes |

> [!TIP]
> **Post-Boot Storage Reclaim (`p10` + `p11` → `6.83 GiB` Total Usable Storage):**
> Because critical Qualcomm/IMEI partitions (`p12`–`p62`) sit physically between `p11` and `p63`, **do NOT merge `p10`+`p11` directly into `p63` via GPT edits**. Instead, once Nura Linux boots standalone from `p63`, reclaim `p10` + `p11` **with zero GPT risk**:
> - **Option A (Separate Clean Mounts — Simplest):** Format `p10` (`1.3 GiB`) as `ext4` → mount at `/home/user` (photos, DNGs, downloads) so all `5.21 GiB` of `p63` stays 100% dedicated to OS packages, libraries, and apps; format `p11` (`320 MiB`) as `/var/cache` or Linux `swap` (`mkswap`).
> - **Option B (Single `1.62 GiB` Logical Volume — LVM):** Combine contiguous `p10` + `p11` via `lvm2` (`pvcreate` + `vgcreate` + `lvcreate`) into one `1.62 GiB` volume mounted at `/home/user`, giving **`5.21 GiB` (`/`) + `1.62 GiB` (`/home/user`) = `6.83 GiB`** total usable space without touching any 🔴 partition!

```mermaid
flowchart LR
    subgraph RECLAIM["💾 Post-Boot Max Storage Layout (6.83 GiB Usable, Zero GPT Edits)"]
        P50["p50 cache (128 MiB) -> /boot (kernels & DTB)"]
        P63["p63 userdata (5.21 GiB) -> / (ALL apps, apk pkgs & /usr/lib)"]
        P10["p10 system (1.3 GiB) -> /home/user (or LVM 1.62 GiB)"]
        P11["p11 vendor (320 MiB) -> /var/cache or swap (or LVM)"]
    end
```

---

## 7. Complete Original 63-Partition GPT Reference (`/dev/mmcblk0`)

<details>
<summary><b>🗂️ Click to expand all 63 live partitions (`mmcblk0p1` – `mmcblk0p63` with exact sectors, UUIDs & safety tags)</b></summary>

*All `PARTUUID`s use sequential numbering `000000XX-0000-0000-0000-000000000000` (`XX` = partition hex `01`–`3f`).*

| `#` | Device | `PARTNAME` | Start | End | Sectors | Size | Filesystem / Label | Safety & Role |
| :-: | :--- | :--- | ---: | ---: | ---: | ---: | :--- | :--- |
| 1 | `mmcblk0p1` | `modem` | `4096` | `176127` | `172032` | `84 MiB` | `vfat` (`00BC-614E`) | 🟡 Modem/WCNSS/MBA firmware blobs |
| 2 | `mmcblk0p2` | `DDR` | `176128` | `176191` | `64` | `32 KiB` | raw | 🔴 LPDDR3 training / CDT |
| 3 | `mmcblk0p3` | `fsg` | `176192` | `179263` | `3072` | `1.5 MiB` | raw | 🔴 Golden EFS/IMEI NV backup |
| 4 | `mmcblk0p4` | `sec` | `179264` | `179295` | `32` | `16 KiB` | raw | 🔴 Qualcomm secure metadata |
| 5 | `mmcblk0p5` | `aboot` | `179296` | `181343` | `2048` | `1 MiB` | raw | 🔴 **Stock Nokia LK Stage-3 Bootloader** |
| 6 | `mmcblk0p6` | `abootbak` | `181344` | `183391` | `2048` | `1 MiB` | raw | 🔴 Backup `aboot` |
| **7** | **`mmcblk0p7`** | **`boot`** | **`183392`** | **`216159`** | **`32768`** | **`16 MiB`** | **Android boot** | **🟢 TARGET: Flash production `lk2nd.img`** |
| 8 | `mmcblk0p8` | `recovery` | `216160` | `265311` | `49152` | `24 MiB` | Android recovery | 🟢 Recovery / TWRP slot |
| 9 | `mmcblk0p9` | `devinfo` | `265312` | `267359` | `2048` | `1 MiB` | raw | 🔴 Unlock & panel splash flags |
| 10 | `mmcblk0p10` | `system` | `267360` | `2993655` | `2726296` | `1.3 GiB` | `ext4` (`LABEL="/"`) | 🟢 Stock Android `/system` (keep for rollback) |
| 11 | `mmcblk0p11` | `vendor` | `2993656` | `3649015` | `655360` | `320 MiB` | `ext4` (`LABEL="vendor"`) | 🟢 Stock Android `/vendor` (keep for rollback) |
| 12 | `mmcblk0p12` | `limits` | `3649016` | `3649079` | `64` | `32 KiB` | raw | 🔴 Thermal / CPR limits |
| 13 | `mmcblk0p13` | `cmnlib` | `3649080` | `3651127` | `2048` | `1 MiB` | raw | 🔴 TrustZone common lib |
| 14 | `mmcblk0p14` | `cmnlibbak` | `3651128` | `3653175` | `2048` | `1 MiB` | raw | 🔴 Backup `cmnlib` |
| 15 | `mmcblk0p15` | `cmnlib64` | `3653176` | `3655223` | `2048` | `1 MiB` | raw | 🔴 TrustZone common lib 64-bit |
| 16 | `mmcblk0p16` | `cmnlib64bak` | `3655224` | `3657271` | `2048` | `1 MiB` | raw | 🔴 Backup `cmnlib64` |
| 17 | `mmcblk0p17` | `keymaster` | `3657272` | `3659319` | `2048` | `1 MiB` | raw | 🔴 Hardware keystore TA |
| 18 | `mmcblk0p18` | `keymasterbak` | `3659320` | `3661367` | `2048` | `1 MiB` | raw | 🔴 Backup `keymaster` |
| 19 | `mmcblk0p19` | `fsc` | `3661824` | `3661825` | `2` | `1 KiB` | raw | 🔴 Modem FS cookie |
| 20 | `mmcblk0p20` | `ssd` | `3661832` | `3661847` | `16` | `8 KiB` | raw | 🔴 TZ encrypted key store |
| 21 | `mmcblk0p21` | `splash` | `3661848` | `3670039` | `8192` | `4 MiB` | raw | 🟡 OEM Nokia boot logo (`simpledrm`) |
| 22 | `mmcblk0p22` | `sbl1` | `3670040` | `3671063` | `1024` | `512 KiB` | raw | 🔴 Stage-1 Secondary Bootloader |
| 23 | `mmcblk0p23` | `sbl1bak` | `3671064` | `3672087` | `1024` | `512 KiB` | raw | 🔴 Backup `sbl1` |
| 24 | `mmcblk0p24` | `rpm` | `3672088` | `3673111` | `1024` | `512 KiB` | raw | 🔴 RPM power/clock firmware |
| 25 | `mmcblk0p25` | `rpmbak` | `3673112` | `3674135` | `1024` | `512 KiB` | raw | 🔴 Backup `rpm` |
| 26 | `mmcblk0p26` | `tz` | `3674136` | `3678231` | `4096` | `2 MiB` | raw | 🔴 Qualcomm TrustZone (`QSEE`) |
| 27 | `mmcblk0p27` | `tzbak` | `3678232` | `3682327` | `4096` | `2 MiB` | raw | 🔴 Backup `tz` |
| 28 | `mmcblk0p28` | `devcfg` | `3682328` | `3682839` | `512` | `256 KiB` | raw | 🔴 TZ device policy config |
| 29 | `mmcblk0p29` | `devcfgbak` | `3682840` | `3683351` | `512` | `256 KiB` | raw | 🔴 Backup `devcfg` |
| 30 | `mmcblk0p30` | `dsp` | `3683352` | `3716119` | `32768` | `16 MiB` | `ext4` (`LABEL="dsp"`) | 🟡 Hexagon ADSP audio firmware |
| 31 | `mmcblk0p31` | `modemst1` | `3716120` | `3719191` | `3072` | `1.5 MiB` | raw | 🔴 **Active EFS / IMEI NV 1** |
| 32 | `mmcblk0p32` | `modemst2` | `3719192` | `3722263` | `3072` | `1.5 MiB` | raw | 🔴 **Active EFS / IMEI NV 2** |
| 33 | `mmcblk0p33` | `securefs` | `3722264` | `3726359` | `4096` | `2 MiB` | `ext4` | 🔴 FIH secure factory store |
| 34 | `mmcblk0p34` | `rf_nv` | `3726360` | `3730455` | `4096` | `2 MiB` | raw | 🔴 FIH RF calibration NV |
| 35 | `mmcblk0p35` | `reserved` | `3730456` | `3734551` | `4096` | `2 MiB` | raw | 🔴 FIH reserved factory data |
| 36 | `mmcblk0p36` | `ftmboot` | `3734552` | `3767319` | `32768` | `16 MiB` | raw | 🟡 FIH Factory Test Mode image |
| 37 | `mmcblk0p37` | `cust_nv` | `3767320` | `3771415` | `4096` | `2 MiB` | raw | 🔴 FIH customer NV |
| 38 | `mmcblk0p38` | `default_nv` | `3771416` | `3775511` | `4096` | `2 MiB` | raw | 🔴 FIH default RF/board NV |
| 39 | `mmcblk0p39` | `hwcfg` | `3775512` | `3777559` | `2048` | `1 MiB` | raw | 🔴 FIH hardware SKU / board ID |
| 40 | `mmcblk0p40` | `sutinfo` | `3777560` | `3777561` | `2` | `1 KiB` | raw | 🟡 FIH SUT metadata |
| 41 | `mmcblk0p41` | `systeminfo` | `3777568` | `3778079` | `512` | `256 KiB` | raw | 🟡 FIH build/version info |
| 42 | `mmcblk0p42` | `ftmlog` | `3778080` | `3843615` | `65536` | `32 MiB` | raw | 🟡 FIH factory test logs |
| 43 | `mmcblk0p43` | `box` | `3843616` | `3859999` | `16384` | `8 MiB` | `ext4` | 🟡 FIH OEM `box` |
| 44 | `mmcblk0p44` | `multi_splash` | `3860000` | `3876383` | `16384` | `8 MiB` | raw | 🟡 Secondary boot/battery logos |
| 45 | `mmcblk0p45` | `hidden` | `3876384` | `3929631` | `53248` | `26 MiB` | `ext4` | 🟡 FIH OEM hidden store |
| 46 | `mmcblk0p46` | `cda` | `3929632` | `3946015` | `16384` | `8 MiB` | `ext4` (`LABEL="cda"`) | 🟡 FIH carrier/region customization |
| 47 | `mmcblk0p47` | `reserved_bak` | `3946016` | `3950111` | `4096` | `2 MiB` | raw | 🔴 Backup `reserved` |
| 48 | `mmcblk0p48` | `deviceinfo` | `3950112` | `3952159` | `2048` | `1 MiB` | raw | 🔴 **Unit serial / MAC identity** |
| 49 | `mmcblk0p49` | `elabel` | `3952160` | `3960351` | `8192` | `4 MiB` | `ext4` (`LABEL="elabel"`) | 🟡 Electronic regulatory label |
| **50** | **`mmcblk0p50`** | **`cache`** | **`3960352`** | **`4222495`** | **`262144`** | **`128 MiB`** | **`ext4`** | **🟢 TARGET: Nura `/boot` (`pmOS_boot`, `PARTUUID=00000032-...`)** |
| 51 | `mmcblk0p51` | `persist` | `4222496` | `4279839` | `57344` | `28 MiB` | `ext4` | 🔴 **Wi-Fi/BT MAC NV + sensor `sns.reg`** |
| 52 | `mmcblk0p52` | `misc` | `4279840` | `4281887` | `2048` | `1 MiB` | raw | 🟡 Bootloader Control Block (BCB) |
| 53 | `mmcblk0p53` | `keystore` | `4281888` | `4282911` | `1024` | `512 KiB` | raw | 🟡 Android FBE keystore |
| 54 | `mmcblk0p54` | `config` | `4282912` | `4282975` | `64` | `32 KiB` | raw | 🟡 Android FRP partition |
| 55 | `mmcblk0p55` | `mota` | `4282976` | `4283999` | `1024` | `512 KiB` | raw | 🟡 OTA state flag |
| 56 | `mmcblk0p56` | `dip` | `4284000` | `4286047` | `2048` | `1 MiB` | raw | 🟡 Device info protection |
| 57 | `mmcblk0p57` | `mdtp` | `4286048` | `4335199` | `49152` | `24 MiB` | raw | 🔴 Qualcomm theft protection |
| 58 | `mmcblk0p58` | `syscfg` | `4335200` | `4336223` | `1024` | `512 KiB` | raw | 🟡 Qualcomm system config |
| 59 | `mmcblk0p59` | `mcfg` | `4336224` | `4344415` | `8192` | `4 MiB` | raw | 🟡 Modem carrier configs |
| 60 | `mmcblk0p60` | `apdp` | `4344416` | `4344927` | `512` | `256 KiB` | raw | 🔴 AP debug policy |
| 61 | `mmcblk0p61` | `msadp` | `4344928` | `4345439` | `512` | `256 KiB` | raw | 🔴 Modem debug policy |
| 62 | `mmcblk0p62` | `dpo` | `4345440` | `4345455` | `16` | `8 KiB` | raw | 🔴 Debug policy override |
| **63** | **`mmcblk0p63`** | **`userdata`** | **`4345456`** | **`15269854`** | **`10924399`** | **`5.21 GiB`** | **raw / F2FS** | **🟢 TARGET: Nura `/` (`pmOS_root`, `PARTUUID=0000003f-...`)** |

</details>
