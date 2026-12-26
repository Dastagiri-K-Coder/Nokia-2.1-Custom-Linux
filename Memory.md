# 🧠 Project Memory & Fast-Resume Guide — Nokia 2.1 (`E2M`) Nura Linux

> **Purpose:** Single-file, low-token project memory & chronological log for continuing work across chats or laptops without re-scanning the 96k-file Linux kernel tree.  
> **Hardware:** Nokia 2.1 (`E2M` / `Dynamo2`) · SoC: Qualcomm Snapdragon 425 (`MSM8917`, `0x12F`) · Board ID: `0xA1` · PMICs: `PM8937` + `PMI8940` (`0x10019` / `0x20040`) · Adreno 308 (`0x03000620`) · 1 GB RAM (`~950 MiB` usable + `1024 MiB` `zstd` ZRAM) · 8 GB eMMC (`mmcblk0p1`–`p63`) · microSD (`mmcblk1p1`, `LABEL=pmOS_root`) · Display: Truly `OTM1290A` 720×1280 (`txd_mp` / `hlt_mp`) · Touch: `ft5426` (`0x38`) · Wi-Fi/BT: `WCN3620`  
> **Target OS / Kernel:** Alpine `edge` / postmarketOS (`Nura Linux`) · Kernel `7.1.3-msm89x7` (`clang` kCFI + Shadow Call Stack ABI)  
> **Git State:** Branch `main` @ `19c0da6d5` (`2026-11-26`) + **Standalone Internal eMMC Nura Linux Achieved (`2026-12-13`: Targets 1–6 + P10.2–P10.4 complete — Battery, GPU/DRM/Lighting, Audio, Wi-Fi/BT/GPS, Camera `S5K4H7`+`GC5025`+Megapixels, Clean Rootfs, `lk2nd` `p7`, `mmcblk0p50` `/boot`, `mmcblk0p63` `/`, Phosh UI live without SD card)**
> **Workspace Path:** `/home/giri/Projects/Temp2/Nokia` *(Debian 13.8 Trixie; migrated from `/home/Shaba/Projects/Nokia` on `2026-12-12`, all path references updated)*.

---

## 1. Quick Resume for New Chats (Read This First — Low-Token Rules)

1. **Clean Git working tree:** Post-copy `0777` filemode noise across ~96k kernel files was cleaned on `2026-12-12` (permissions restored from `git ls-files -s`: `95,374` `0644`, `1,385` `0755`, `104` symlinks skipped). Plain `git status -sb` now shows only real content diffs and untracked files.
2. **Do NOT trust older diagnostic docs blindly.** `DD.md` (`simpledrm` workaround) and `Nokia_NuraLinux_DeepAnalysis.md` (`module_blacklist=msm` era) are **historical** snapshots — full `msm` DRM/KMS + Adreno 308 + `otm1290a` + PMI8940 battery + ADSP/WCD audio are **already working**.
3. **Never overwrite `linux/` changes via `make defconfig` or `make` blindly.** Local `linux/` (`7.1.3-msm89x7`) builds `Image.gz` + in-tree modules with `ARCH=arm64 LLVM=-19` (`clang-19`, `ld.lld-19`, `CONFIG_CFI_CLANG=y` + `CONFIG_SHADOW_CALL_STACK=y`, `.gnu.linkonce.this_module == 0x4c0`). Always build `msm.ko` in-tree (`make ARCH=arm64 LLVM=-19 modules`) rather than external `M=...` and strip debug symbols (`llvm-strip-19 --strip-debug`) before `zstd` compression and `nura-build/initramfs` / rootfs sync. DTB compilation uses `cpp` + `dtc`.
4. **Keep `dts/` and kernel/`lk2nd` DTS in strict sync** (`diff -u` is currently empty for both).
5. **Standalone Boot & Recovery Controls:** Normal `Power` cold-boots **Nura Linux** standalone (`aboot` `p5` → `lk2nd` `p7` → `mmcblk0p50` `/boot` `ext2` → `mmcblk0p63` `/` `5.1G`). From power-off, `Power + Vol Down` enters **Stock Fastboot (`E2M`)** (`sudo reboot bootloader` also goes here). Pressing `Vol Down` as the splash appears after `Power` enters **`lk2nd` Fastboot (`lk2nd-msm8952`)**. Always test risky kernel changes via `./tether-boot.sh` first; SSH via `ssh -i /tmp/nokia_key user@172.16.42.1` (password `147147`).

---

## 2. Chronological Project History Log

| Date | Milestone / Commit | Summary of Changes & Verified Outcomes |
|:---|:---|:---|
| `2026-11-22`–`24` | `00eed2a78` *(Initial Commit)* | Installed toolchains, backed up all 23 stock partitions (`backup/`, `1.9 GB` + `sha256sums.txt`), extracted 19 stock DTBs (`stock/dtbs/msm8917-e2m-mp.dts`, 11,231 lines), ported `lk2nd` (`lk2nd-msm8952`), generated `panel-nokia-e2m-otm1290a{,-hlt}.c` (patched with `vdd`/`vddio` bulk regulators + `nokia,e2m-panel` compat), archived BSP panel code (`archive/`), wrote initial `dts/msm8917-nokia-e2m.dts` & `build-nura-rootfs.sh`. |
| `2026-11-25` | `7f9bfef4a` *(Display Fix)* | Solved lit-black screen via `simpledrm` continuous splash (`cont_splash_mem` `0x90001000` `no-map`, MDSS clocks/GDSC on `framebuffer0`, `lk2nd,pass-simplefb`, `clk_ignore_unused pd_ignore_unused`, `module_blacklist=msm`, `32 MB` `boot.img` + `pmos.stowaway`), added USB gadget modules to `initramfs`, created `tether-boot.sh`, `DD.md`, `dd2.txt`. |
| `2026-11-26` | `19c0da6d5` *(HEAD — Core Bring-up)* | Fixed `&xo_board` (`19.2 MHz`), `&sleep_clk` (`32.768 kHz`), `sdhc_1` HS200 + `rpmpd` → internal eMMC `mmcblk0` (63 parts) working; fixed `6c000.phy` XO clock + `usb0` (`172.16.42.1/24`) + `unudhcpd` + `sshd`; fixed BusyBox FHS symlinks, `fakeroot` perms, `zram0` (`1024 MiB` `zstd`); added `&wcnss`/`wcn3620` + `msm-firmware-loader` symlinks (`wlan0` registered, `DOWN`); added `consoleblank=0` + `unblank.start`. Documented in `Nokia_NuraLinux_DeepAnalysis.md`, `Current Project Repo Structure Guide.md`, `README.md`. |
| `2026-11-28` | *Uncommitted* (`Updates.txt` + **Target 1: Battery**) | Audited `PMI8940` vs `pmi8950.dtsi` (`qcom-smbchg.c` / `pmi8994_fg.c`) & stock `FIH HE338COS` / `HE341LISHEN` profiles. Added `simple-battery` (4.35 V float, 1.0 A ceiling), `&pmi8950_fg`, `&pmi8950_smbcharger` to `msm8917-nokia-e2m.dts`. **Verified live:** `qcom-battery` (`99%`, `4.269 V`, `32.0 °C`) & `qcom-smbchg-usb` (`[SDP]`, `500 mA`), zero SPMI/SRAM IMA faults. |
| `2026-11-28` | *Uncommitted* (**Target 2: GPU + DRM/KMS**) | Removed `module_blacklist=msm`, enabled `&mdss`, `&mdss_dsi0`, `&mdss_dsi0_phy`, `panel_default` (`gpio60`, `gpio98`), deleted `opp-400000000` in `&gpu_opp_table`, and patched `linux/drivers/gpu/drm/msm/msm_gpu.c:disable_clk()` (`27000000` → `19200000` `P_XO`) to prevent `gpll0` clock-walk external aborts on `sdcc1`/`sdcc2`. Rebuilt Clang kCFI/SCS ABI-matched `msm.ko.zst` & `panel-nokia-e2m-otm1290a{,-hlt}.ko.zst`, rebuilt `nura-rootfs.img` (`1.2 GB`), and **verified live** in `gpu_logs.txt` (`/dev/dri/card1` `DSI-1 720x1280`, `/dev/dri/renderD128` `03000620`, `mmcblk0` `151.7 MB/s`). |
| `2026-11-29` | *Uncommitted* (**Target 3: Audio**) | Added `msm8937-qdsp6.dtsi`, `&adsp`, `&adsp_mem`, `&apr`, `&lpass_codec`, `&wcd_codec`, `&sound` (`nokia-e2m`), dual `awinic,aw8738` PAs (`gpio92`/`93`), `WAS4761Q` HP switch (`gpio94`), US/EU mic hog (`gpio63`). Compiled DTB + rebuilt `nura-build/output/boot.img` & `SHA256SUMS.txt`. **Verified live** (`card 0: nokiae2m`, `speaker-test`, `arecord` + UCM2 on live SD card). Updated `Implementation Plan.md` & `Granular Task.md`. |
| `2026-12-12` | *Host Migration* (New Laptop) | Project copied from `/home/Shaba/Projects/Nokia` to `/home/giri/Projects/Temp2/Nokia`. Cleaned `0777` git filemode noise, audited tree, and created `Memory.md`. |
| `2026-12-12` | *Uncommitted* (**GPU Stability + QRTR/UI Fix**) | Fixed hardcoded `/home/Shaba/Projects/Nokia` paths across scripts/docs and installed missing host build tools (`clang-19`, `dtc`, `abootimg`, `proot`, `qemu-aarch64`). Evaluated `Adreno 308 Full Compatible Kernel/` (obsolete/ABI-incompatible; kept `FD_MESA_DEBUG="noblit,inorder"`). Fixed `gpll3` `.width = 4` in `gcc-msm8917.c` (`700 MHz` floor clamp → `598 MHz`), added `a3xx_irq()` fault logging in `a3xx_gpu.c`, added `PD_FLAG_NO_DEV_LINK` `gx`/`cx` (`RPMPD_VDDCX_VFL`) + `required-opps` in `adreno_gpu.c` + DTS (`VDDCX` brownout prevented), set `GSK_RENDERER=cairo` + `FD_MESA_DEBUG="noblit,inorder"` (`adreno-quirks.sh`, `/etc/environment`), and disabled unused modem QRTR services (`rmtfs`, `msm-modem-uim-selection`, `msm-modem-wwan-port`, `modem-gnss` in `build-nura-rootfs.sh` & device) removing 47× `node with id 0 not found in QRTR bus` errors & ~45s boot stall. **Verified live:** clean `/var/log/boot.log`, `phoc` + `phosh` active, `598 MHz` GPU scaling cleanly (`last-fence: 10585`, zero hangs). |
| `2026-12-13` | *Uncommitted* (**Full Live Tether-Boot Verification — Targets 1–4 Archived**) | Confirmed via live RAM tether-boot of the QRTR/GPU-fixed update that **Wi-Fi (`wcn36xx` / `wlan0`), Bluetooth (`btqcomsmd`), Audio (`ADSP`/`WCD`/`aw8738`/`WAS4761Q`/UCM2), GPS/Location, Display & Display Lighting (`pmi8950_wled`), Touch, Battery/Charging (`PMI8940`), Adreno 308 GPU, and Phosh UI** all work end-to-end on hardware. Archived **Phases 0–7 (Baseline + Targets 1–4)** in `Implementation Plan.md` and `Granular Task.md`; remaining targets are **Camera (Target 5)**, **PM/Suspend & `build-nura-rootfs.sh` consolidation (Target 6)**, and **USB OTG/Standalone Flash (Target 7)**. |
| `2026-12-13` | *Uncommitted* (**Target 5: Camera + Megapixels UI & PM Verified Live**) | Verified `s2idle` suspend/resume (`RESUMED_RC=0`, RTC wakeup), removed `clk_ignore_unused`/`pd_ignore_unused`, synced live `nokia-e2m` UCM2 + `wifi-powersave-off.conf` + `postmarketos-ui-phosh` to `overlay/` & `build-nura-rootfs.sh`, ported mainline V4L2 drivers `s5k4h7.c` (`0x487b` rear, `3264×2448`) & `gc5025.c` (`0x5025` front, `2592×1944`), enabled `&cci` + `&camss`, captured live RAW10 frames (`9,987,840 B` & `6,298,560 B`) & `libcamera` RGB captures (`cam -c 1` `20.22 FPS`, `cam -c 2` `30.16 FPS`), installed Megapixels stack in Phosh (`1.9 GiB` free on `3.6 GiB` root), configured `overlay/usr/share/megapixels/config/nokia,e2m.conf` + `me.gapixels.Megapixels.desktop` (`GSK_RENDERER=gl`), and verified `megapixels-getframe` (`Rear` + `Front` + switching `SWITCH_OK`) and live Megapixels GLES 3.0 viewfinder in Phosh (`~/Pictures`). Archived **Phase 8 (Target 5)**. |
| `2026-12-13` | *Uncommitted* (**Clean Rootfs + Phosh UI + Complete eMMC GPT/NV Backup**) | Fixed `build-nura-rootfs.sh` (`apk.static` v3, deferred `.pre-install`/`.post-install`, `systemd-sysusers`, `update-mime-database`, `dbus-daemon-launch-helper` `4750 root:messagebus`, `unix_chkpwd` `2755 root:shadow` + setuid bins, daemon ownership, custom `Image.gz` + full `make modules_install`, `2200M` ext4); extracted 63-partition eMMC GPT map into [Nokia2.1_Partiton_Details.md](./Nokia2.1_Partiton_Details.md); **completed `backup/extra_nv/` (`40` files, `84 MB`, `sha256sums.txt` all `OK`)**. |
| `2026-12-13` | *Uncommitted* (**Target 7 Cutover — Standalone Internal eMMC Boot Live**) | Formatted `mmcblk0p50` (`cache`, `120M`) as strict `ext2` (`filetype sparse_super large_file`, `extlinux/extlinux.conf`, `pmos.root=/dev/mmcblk0p63 pmos.boot=/dev/mmcblk0p50`), flashed `nura-rootfs.img` to `mmcblk0p63` (`userdata`, `5.1G`, `3.6G` free), flashed `lk2nd.img` (`295 KB`, `WITH_LK2ND_BOOT=1`, no `LK2ND_FORCE_FASTBOOT`) to `boot` (`p7`), removed microSD, and **verified cold standalone boot (`STANDALONE_BOOT_VERIFIED`)**: Phosh + lockscreen unlock (`unix_chkpwd` `2755 root:shadow`), `zram0` `1G`, `card1` + `renderD128`, `nokiae2m`, `wlan0`, `hci0`, `qcom-battery` (`99%`), and dual camera capture (`s5k4h7` + `gc5025`) all active from internal eMMC. |

---

## 3. Current Subsystem Status (Ground Truth as of `2026-12-13`)

| Subsystem | Status | Actual Implementation Details |
|:---|:---|:---|
| **lk2nd Bootloader** | ✅ **Working (Archived P1)** | `nura-build/output/lk2nd.img` (`295 KB`, matches `lk2nd/build-lk2nd-msm8952/lk2nd.img`); matches `E2M`/`dynamo2`/`Dynamo_00EEA`, `txd_mp`/`hlt_mp`, `pass-simplefb`, Vol keys. *(Audited `config.h` & binary strings: `WITH_LK2ND_BOOT 1` enabled and `LK2ND_FORCE_FASTBOOT` is NOT set — already auto-boot capable.)* |
| **Display, Lighting & Touch** | ✅ **Working (Archived P2/P5)** | Native `msm` DPU (`1a01000`) + `DSI-1` (`720x1280`) + `panel-nokia-e2m-otm1290a{,-hlt}.ko.zst` + `pmi8950_wled` display lighting/backlight verified live; `focaltech,ft5426` (`0x38`, IRQ `gpio65`, reset `gpio64`), Vol Down (`gpio91`), Vol Up (`pm8937_resin`). |
| **Adreno 308 GPU** | ✅ **Working (Archived P5)** | `/dev/dri/renderD128` (`03000620`), `a300_pm4.fw` + `a300_pfp.fw`; `gpll3` `.width = 4` (`19.2`/`270`/`484.8`/`523.2`/`598 MHz`); `PD_FLAG_NO_DEV_LINK` `gx`/`cx_vfl` (prevents `VDDCX` brownout, though `cx_vfl` remains `off-0`); `a3xx_irq()` fault logging; `GSK_RENDERER=cairo` + `FD_MESA_DEBUG="noblit,inorder"` (`phoc` GLES active, `last-fence: 10585`). |
| **Storage (eMMC + SD)** | ✅ **Working (Archived P3)** | `sdhc_1` HS200 (`mmcblk0p1`–`p63`, `7.28 GiB`, `151.7 MB/s`); `sdhc_2` microSD (`mmcblk1p1`, `LABEL=pmOS_root`). |
| **USB Networking & SSH** | ✅ **Working (Archived P3)** | `ci_hdrc.0` (`dr_mode = "peripheral"`, dummy extcon `usb_vbus`), `6c000.phy`, `usb0` `172.16.42.1/24` + `unudhcpd` + `sshd`. |
| **Battery & Charging** | ✅ **Working + Critical-Action Fix** | `PMI8940` bound via `pmi8950_smbcharger` + `pmi8950_fg` + `simple-battery` (`4.35 V` float, `1.0 A` max). Fixed post-unlock `e-poweroff` / Phosh error loop at `1–2%` SoC unplugged: stock `/etc/UPower/UPower.conf` (`PercentageAction=2.0`, `AllowRiskyCriticalPowerAction=false`, `CriticalPowerAction=HybridSleep`) fell back to `PowerOff` 2s after `phrog` unlock (`gsd-power`/`upowerd` triggered `elogind` `e-poweroff` mid-session, killing `mobi.phosh.Shell.desktop` with signal 6 during shutdown). Updated `/etc/UPower/UPower.conf` & `overlay/etc/UPower/UPower.conf` (`PercentageLow=15.0`, `PercentageCritical=5.0`, `PercentageAction=1.0`, `AllowRiskyCriticalPowerAction=true`, `CriticalPowerAction=Ignore`; verified `GetCriticalAction` = `'Ignore'`). |
| **Audio (ADSP/WCD/PAs) & Media** | ✅ **Working + Media Players** | `boot.img` & DTS have full ADSP/APR/WCD/`aw8738`/`WAS4761Q` support and live audio (`card 0: nokiae2m`, UCM2). Added `mpv` (`0.42.0`, `etc/mpv/mpv.conf` `vo=gpu` + `profile=fast` avoiding Adreno 308 `gpu-next` GL errors), `celluloid` (`0.30` GTK4/Phosh GUI), and `mpg123` (`1.33.7`), persisted in `build-nura-rootfs.sh`. |
| **Wi-Fi (`wcn36xx`) & Hotspot** | ✅ **Working + Single-Radio AP Fixed** | `&wcnss` + `wcn3620` active (2.4 GHz single-radio STA/AP; no concurrent STA+AP in `wcn36xx`). Fixed AP `wpa_supplicant` `alg=4` `IGTK` `err=-22` & MAC churn (`err=7`) via `/etc/NetworkManager/conf.d/90-wcn36xx-hotspot.conf` (`wifi-sec.pmf=1`, `wifi.scan-rand-mac-address=no`, `wifi.cloned-mac-address=preserve`), `/etc/polkit-1/rules.d/50-networkmanager.rules`, and `nura-hotspot` / `nura-hotspot.desktop` (auto-disconnects client Wi-Fi before starting `Hotspot` `10.42.0.1/24` + `dnsmasq` + `nftables` NAT; persisted in `overlay/`). |
| **Bluetooth (`btqcomsmd`)** | ✅ **Working + OBEX File Transfer** | `CONFIG_BT_QCOMSMD=m`; `bluez` + `obexd-enhanced` (`org.bluez.obex`) + `blueman` (`blueman-applet` auto-accept OBEX Agent, `blueman-sendto`, `blueman-manager`, `~/Downloads` via `90_nura-blueman.gschema.override`) live & persisted in `build-nura-rootfs.sh`. |
| **GPS / Location** | ✅ **Working (Archived P7)** | GPS/location services verified working live via tether-boot of the QRTR/GPU-fixed update. *(Persist live location/GNSS userspace config into `build-nura-rootfs.sh` in P9.3.)* |
| **Camera (`CAMSS`/`CCI`)** | ✅ **Working + Phosh App (Archived P8)** | `1b0c000.cci` + `1b34000.camss` (`/dev/media0`, `/dev/video0`–`5`) + `s5k4h7.ko.zst` (rear `1-0010`, `0x487b`, `3264×2448` `GBRG10P`) & `gc5025.ko.zst` (front `2-0037`, `0x5025`, `2592×1944` `BGGR10P`); V4L2 RAW10, `libcamera` `cam`, `megapixels-getframe`, and Phosh **Megapixels** (`nokia,e2m.conf` + `GSK_RENDERER=gl` desktop launcher + `postprocessd-megapixels`) verified live on clean rootfs (`CLEAN_BOOT_CAM_OK`, `2.2 GiB` free). |
| **Power Mgmt & Rootfs Sync** | ✅ **Clean Rootfs + Apps Live on Internal eMMC (`P9.1`–`P9.4` Done)** | `phoc` + `greetd`/`phrog` + `phosh` + **Megapixels** + **Thunar** (`thunar`, `thunar-archive-plugin`, `file-roller`, `gvfs`, `gvfs-mtp`) + **Portfolio** + **rf-phosh** (`Nura_Linux Apps/rf-phosh`, `2.8 MB` Rust GTK4/libadwaita portrait file manager cross-compiled `aarch64-unknown-linux-musl`, installed & staged in `overlay/`) + **Blueman** (`blueman`) + **Headless Mode** toggle (`nura-headless.desktop` / `nura-mode-ctl` / `nura-ui` via `z90-nura-headless` sudoers: stops `greetd`, `brightness=0`/`bl_power=4`, drops RAM `430→190 MB` over live SSH) installed on live phone and persisted in `build-nura-rootfs.sh` + `overlay/`. Enabled `wipe_tmp="YES"` in `/etc/conf.d/bootmisc` (`overlay/etc/conf.d/bootmisc`) so `/tmp` stale camera buffers cannot exhaust `/` ext4 inodes across reboots, and persisted `overlay/usr/share/glib-2.0/schemas/90_nura-wallpaper.gschema.override` (`blobs-l.svg`/`blobs-d.svg` replacing heavy 16-bit `2000x2000.png` & missing `adwaita-timed.xml` so Phosh home/lockscreen backgrounds render cleanly). Idle drain (`P9.2`): `[s2idle]`, `schedutil`, `mx`/`cx_vfl` `off-0`; pending disconnected idle-drain tuning & active `cx_vfl` voting. |
| **USB OTG & Standalone** | ✅ **True Standalone Internal eMMC Boot Live (P10.2–P10.4 Verified)** | Cold-booting standalone without microSD from Stock `aboot` (`p5`) → flashed `lk2nd.img` (`p7`) → `mmcblk0p50` (`/boot` `ext2`, `120M`, `89.2M` free) → `mmcblk0p63` (`/` `5.1G`, `3.6G` free, `26%`); user confirmed cold boot into **Phosh UI** without SD card (`STANDALONE_BOOT_VERIFIED`). Boot keys: `Power + Vol Down` → Stock `E2M` Fastboot; `Power` then `Vol Down` at splash → `lk2nd` Fastboot. Pending optional: `P10.1` USB OTG hardware extcon + `P9.2` idle drain + optional `p10` (`1.3 GiB`) `/home/user` reclaim (`p11` `vendor` must remain intact for `msm-firmware-loader`). |

---

## 4. Laptop Migration & Environment Audit (`2026-12-12`)

Current status in `/home/giri/Projects/Temp2/Nokia` (Debian 13.8 Trixie):

1. **Uncommitted Working Tree vs `HEAD` (`19c0da6d5`):**
   - **Modified tracked files:**
     - `dts/msm8917-nokia-e2m.dts` & `linux/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dts` (identical, 550 lines — Targets 1–3 + `gpu` `gx`/`cx` `RPMPD_VDDCX_VFL` & `required-opps`)
     - `linux/drivers/clk/qcom/gcc-msm8917.c` (`gpll3` `.width = 4`), `linux/drivers/gpu/drm/msm/adreno/a3xx_gpu.c` (fault IRQ logging), `linux/drivers/gpu/drm/msm/adreno/adreno_gpu.c` (`PD_FLAG_NO_DEV_LINK` `gx`/`cx` attachment), `linux/drivers/gpu/drm/msm/msm_gpu.c` (`27000000` → `19200000` clock fix)
     - `build-nura-rootfs.sh` (updated workspace paths, `adreno-quirks.sh`, disabled unused modem QRTR OpenRC services), `poweroff.sh`, `tools/parse_dtbs.py` (fixed `/home/giri/Projects/Temp2/Nokia` paths)
     - `nura-build/output/SHA256SUMS.txt`, `Memory.md`, `Implementation Plan.md`, `Granular Task.md`, `Current Project Repo Structure Guide.md`, `Nokia_NuraLinux_DeepAnalysis.md`, `DD.md`, `.gitignore`
   - **Untracked root/build/reference files:** `Memory.md`, `Updates.txt`, `gpu_logs.txt`, `nura-build/initramfs` (`11.2 MB`), `Adreno 308 Full Compatible Kernel/`.
   - **File permissions restored:** Tracked files match Git index modes (`0644`/`0755`).

2. **Host Path & Tooling Status:**
   - **Paths fixed:** `build-nura-rootfs.sh`, `poweroff.sh`, `tools/parse_dtbs.py`, and active markdown docs updated from `/home/Shaba/Projects/Nokia` → `/home/giri/Projects/Temp2/Nokia` (only `tools/venv/` still carries old shebangs; use `python3` or recreate `venv`).
   - **Installed tools:** `git`, `clang-19`, `ld.lld-19`, `llvm-strip-19`, `dtc`, `abootimg`, `proot`, `qemu-aarch64`, `fakeroot`, `fastboot`, `adb`, `python3`.

3. **Artifact Sync State:**
   - `nura-build/output/boot.img` (`32 MB`), `SHA256SUMS.txt` updated (`2026-12-13`) with clean bootflags (no `clk/pd_ignore_unused`), `&cci` + `&camss` + `s5k4h7`/`gc5025` DTB, and `s5k4h7.ko.zst`/`gc5025.ko.zst` deployed to both live microSD rootfs and `nura-build/rootfs/`.
   - Live microSD rootfs configs (`nokia-e2m.conf`, `Nokia/e2m/HiFi.conf`, `wifi-powersave-off.conf`, `megapixels/config/nokia,e2m.conf`, `me.gapixels.Megapixels.desktop`), `postmarketos-ui-phosh`, `megapixels` stack packages, `/etc/environment` Adreno quirks, custom `Image.gz` + full ABI-matched `make modules_install` `.ko.zst` tree, and clean bootflags are compiled into `nura-build/output/nura-rootfs.img` (`2.2G` / `2200 MiB`) and `boot.img` (`32M`), verified `OK` in `SHA256SUMS.txt` and live-booted on `/dev/mmcblk1p1`.

---

## 5. Complete File-by-File Map (With Linked Docs)

### Core Documentation & Linked Memory Files
| File | Role & State | Link |
|:---|:---|:---|
| `Memory.md` | **Canonical low-token memory, history log & migration state** *(2026-12-13)* | [Memory.md](./Memory.md) |
| `Implementation Plan.md` | Architecture, hardware blueprint, archived P0–P7 & active roadmap P8–P10 *(synced w/ Targets 1–4 archived)* | [Implementation Plan.md](./Implementation%20Plan.md) |
| `Granular Task.md` | Dependency graph (`P0.1`–`P10.4`), commands, traps & verification gates *(P0–P7 archived; P8–P10 active)* | [Granular Task.md](./Granular%20Task.md) |
| `Nokia2.1_Partiton_Details.md` | **Live eMMC 63-partition GPT blueprint & internal Nura flashing plan** *(2026-12-13, diagrams & backup script)* | [Nokia2.1_Partiton_Details.md](./Nokia2.1_Partiton_Details.md) |
| `Current Project Repo Structure Guide.md` | Directory & file guide *(updated `2026-12-13` to match Targets 1–4 archived & `Memory.md`)* | [Current Project Repo Structure Guide.md](./Current%20Project%20Repo%20Structure%20Guide.md) |
| `Nokia_NuraLinux_DeepAnalysis.md` | **Historical (`2026-11-26`):** eMMC/USB/Wi-Fi/init root-cause report & resolution log | [Nokia_NuraLinux_DeepAnalysis.md](./Nokia_NuraLinux_DeepAnalysis.md) |
| `DD.md` | **Historical (`2026-11-25`):** `simpledrm` handoff fix before Target 2 full `msm` KMS | [DD.md](./DD.md) |
| `.gitignore` | Excludes `backup/`, `*.img`, `nura-build/rootfs/`, `*.dtb`, `*.ko`, `tools/venv/`, logs, photos | [.gitignore](./.gitignore) |
| `Updates.txt` | **Untracked (`2026-11-28`):** Source gap audit that kicked off Targets 1–7 roadmap | [Updates.txt](./Updates.txt) |
| `gpu_logs.txt` | **Untracked (`2026-11-28`):** Live Target 2 verification capture (`renderD128`, `gpll0`, `mmcblk0` `151.7 MB/s`) | [gpu_logs.txt](./gpu_logs.txt) |
| `README.md` | Repo overview, hardware spec table & quickstart commands | [README.md](./README.md) |
| `dd2.txt` | **Historical:** Tether-boot FBE/microSD/netboot notes, `reboot bootloader` syscall, `/proc/cmdline` panel ID tips | [dd2.txt](./dd2.txt) |
| `Nokia.txt` | **Historical:** Step-by-step headless & headed `pmbootstrap` porting Q&A | [Nokia.txt](./Nokia.txt) |
| `SomeInfoBySeniorDeveloper.txt` | **Historical:** Early blank-display & `simple-framebuffer` troubleshooting notes | [SomeInfoBySeniorDeveloper.txt](./SomeInfoBySeniorDeveloper.txt) |

### Root Scripts & Media
- [build-nura-rootfs.sh](./build-nura-rootfs.sh) — Master rootless builder (`apk.static` v3 + `proot` + `fakeroot` + `abootimg`); builds `nura-rootfs.img` (`2200M`) & `boot.img` (`32M`) with Phosh UI, Megapixels, full ABI-matched `make modules_install`, UCM2/Wi-Fi overlays, MIME/GL caches, and setuid/setgid fixes (`unix_chkpwd`, `dbus-daemon-launch-helper`).
- [tether-boot.sh](./tether-boot.sh) — Two-stage RAM boot script (`stock fastboot` → `lk2nd.img` → `boot.img`). Portable (`SCRIPT_DIR`).
- [poweroff.sh](./poweroff.sh) — Boots `lk2nd.img` if needed and runs `fastboot oem poweroff`. *(Paths updated to `/home/giri/Projects/Temp2/Nokia`.)*
- `photo_6070970207892610322_y.jpg`, `photo_6070970207892610323_y.jpg` — Historical boot/console screen photos (gitignored).

### Active Device Trees & Modified Kernel/Bootloader Trees
- `dts/` — Root working copies (`diff -u` clean against active trees):
  - [dts/msm8917-nokia-e2m.dts](./dts/msm8917-nokia-e2m.dts) ↔ `linux/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dts` (550 lines; Targets 1–3 + GPU `gx`/`cx_vfl` + `required-opps` active)
  - [dts/lk2nd-msm8917-nokia-e2m.dts](./dts/lk2nd-msm8917-nokia-e2m.dts) ↔ `lk2nd/lk2nd/device/dts/msm8952/msm8917-nokia-e2m.dts` (45 lines)
- `linux/` — `7.1.3-msm89x7` kernel tree (`LLVM=-19` kCFI/SCS build):
  - `arch/arm64/boot/dts/qcom/{msm8917-nokia-e2m.dts,msm8917-nokia-e2m.dtb,Makefile}` (line 120 registers `msm8917-nokia-e2m.dtb`)
  - `drivers/clk/qcom/gcc-msm8917.c` (`gpll3` `.width = 4`), `drivers/gpu/drm/msm/msm_gpu.c` (`disable_clk()` → `19200000` Hz `P_XO`), `adreno/a3xx_gpu.c` (`a3xx_irq()` logging), `adreno/adreno_gpu.c` (`PD_FLAG_NO_DEV_LINK` `gx`/`cx` + `required-opps`), `msm.ko.zst` (`448 KB`, Clang kCFI/SCS)
  - `drivers/gpu/drm/panel/msm89x7-generated/` (`panel-nokia-e2m-otm1290a{,-hlt}.{c,ko.zst}` patched with `vdd`/`vddio` regulators & `nokia,e2m-panel` compat; `Kconfig`, `Makefile`)
  - `.config` (`222 KB`, matches `nura-build/rootfs/boot/config`: `SMBCHG=y`, `PMI8994_FG=y`, `DRM_SIMPLEDRM=y`, `DRM_MSM=m`, `WCD_*=m`, `QCOM_APR=m`, `Q6V5_PAS=m`, `CAMSS=m`, `WCN36XX=m`, `BT_QCOMSMD=m`)
- `lk2nd/` — Secondary bootloader (`lk2nd/device/dts/msm8952/{msm8917-nokia-e2m.dts,rules.mk}`, built output `build-lk2nd-msm8952/lk2nd.img` `295 KB`).
- `linux-panel-drivers/` — Panel generator (`config/nokia-e2m.sh`, `generate.sh`, `dtb/nokia-e2m.dtb`, `out/nokia-e2m/`, `linux-mdss-dsi-panel-driver-generator/`).
- `archive/panels/otm1290a_720p_video_txd_mp/` — Preserved BSP panel reference (`lk_panel_*.h`, `panel-otm1290a-txd-mp.c`, `panel-otm1290a-txd-mp.dtsi`, `panel-simple-otm1290a-txd-mp.c`).

### Stock Backups, Reference DTBs, Logs, Build & Tools
- `backup/` *(2.0 GB, gitignored)* — `backup/` (`1.9 GB`, 22 stock partition images + `sha256sums.txt`) + `backup/extra_nv/` (`84 MB`, `40` verified files: `gpt_primary_2048s.bin`, `gpt_backup_last64s.bin`, `mmcblk0boot0/1.img`, `DDR`, `sec`, `devinfo`, `rf_nv`, `hwcfg`, `deviceinfo`, `securefs`, `cust_nv`, `default_nv`, `ftmboot`, `mcfg`, `mdtp`, `*_bak`, `sha256sums.txt`).
- `stock/` — `dtbs/msm8917-e2m-mp.dts` (11,231-line decompiled E2M MP DTS), `dtbs/00_kernel`, DTBs `01`–`19_*.dtb` (gitignored), `twrp_device_fih_E2M/` (TWRP board config & `recovery.fstab`), `twrp_e2m.img` (`24 MB`, gitignored), `twrp_inspect/`.
- `nura-build/` — `initramfs` (`11.2 MB`, untracked), `rootfs/` (gitignored Alpine/pmOS `7.1.3-msm89x7` tree), `output/{boot.img,lk2nd.img,nura-rootfs.img,SHA256SUMS.txt}` (all checksums verified `OK`).
- `Mass Storage Logs/` *(gitignored)* — Historical `PMOS_LOGS` dump (`dmesg.txt` from `simpledrm`+`module_blacklist=msm` boot, `cmdline.txt`, `blkid.txt`, `partitions.txt` showing 63 eMMC parts, `fdt.dtb` older hash `faa6eb08...`, `pmOS_init.txt`, `README.txt`, `_info`, `nokia-e2m-edge-7.1.3-msm89x7.tar.gz`).
- `tools/` — [tools/parse_dtbs.py](./tools/parse_dtbs.py) + `venv/` (Python 3.13 venv, gitignored; recreated/system `python3` recommended due to old shebangs).

---

## 6. Next Chat Action Queue (Start Here)

1. **Finish Optional Power/USB Tuning (`P9.2` & `P10.1`):**
   - Standalone internal eMMC boot (`mmcblk0p50` `/boot` `ext2` + `mmcblk0p63` `/` `5.1G` + `p7` `lk2nd.img`) is complete & verified live (`STANDALONE_BOOT_VERIFIED`).
   - Remaining optional refinements: active `cx_vfl` GPU corner voting & disconnected idle drain (`P9.2`), `P10.1` USB OTG dual-role migration (`&usb` real hardware extcon), and optionally reclaiming `p10` (`system`, `1.3 GiB`) as `/home/user` (keep `p11` `vendor` intact — `msm-firmware-loader` mounts `/run/msm-firmware-loader/mnt/vendor`!).
2. **Keep `tools/venv` or `Adreno 308 Full Compatible Kernel/` housekeeping optional:** Do not apply `Adreno 308 Full Compatible Kernel/` kernel/DTS patches (incompatible `msm8917` tree/ABI); only its `FD_MESA_DEBUG="noblit,inorder"` quirk is needed and already integrated.
