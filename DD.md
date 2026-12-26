# Nokia 2.1 Linux Display Fix

> **Historical Note (`2026-11-25`):** This diagnosis solved the initial `simpledrm` continuous-splash handoff (`module_blacklist=msm`). In **Target 2** (`2026-11-28`), `module_blacklist=msm` was removed and full `msm` DRM/KMS + Adreno 308 + `otm1290a` panel drivers were enabled and verified live. See [Memory.md](./Memory.md) for current display state.

## Prompt:
https://github.com/shabababa143-lang/Nokia-2.1-Custom-Linux/tree/main 
Analyze the Repo, I had Successfully designed lk2nd for nokia 2.1 a secondady bootloader
working well with root access to backup and test any other img.. But the
nura-linux_rootfs.img is loaded in system Partition along side actual nomia
android 10, and tried to boot is using the boot.img of nura... It is booting
successfully, but display is not getting Or showing the content.. But backlight
is working and display is "ON" mode.. But no data is displayed... I have
currently using teather boot to about brick..? I have Tried may Time Modified
Respective Ways to Get on Display..? Find out the Code issue.. And Suggest the fix..

## Response:
The symptom—**backlight ON, panel powered, but blank/black screen** after `lk2nd` hands off to the mainline kernel—is a classic Qualcomm **MSM8917 + MIPI DSI Video Mode (`OTM1290A`)** handoff failure. Because the **Truly OTM1290A** (`720×1280` video mode) has no internal frame buffer (GRAM), it requires a continuous pixel stream from the SoC's MDP/DSI hardware; meanwhile, the `PMI8940` WLED backlight stays lit independently once enabled by the bootloader.

Based on the architecture documented in [Nokia-2.1-Custom-Linux](https://github.com/shabababa143-lang/Nokia-2.1-Custom-Linux) and [Granular Task.md](https://github.com/shabababa143-lang/Nokia-2.1-Custom-Linux/blob/main/Granular%20Task.md), there are **four specific code/configuration issues** causing the display output to drop during Linux boot:

---

### 1. Mainline Linux Gates Off the Bootloader's MDSS/DSI Clocks & Power Domain
In [Nokia-2.1-Custom-Linux](https://github.com/shabababa143-lang/Nokia-2.1-Custom-Linux), your boot configuration relies on continuous splash handoff (`simpledrm` on `cont-splash@90001000` with `lk2nd.pass-simplefb console=tty0`).
* **What happens in code:** `lk2nd` leaves the MDP DMA engine scanning `0x90001000` out over `DSI0`. However, mainline `simpledrm` (`simple-framebuffer`) is a generic memory-mapped framebuffer driver—it does **not** claim Qualcomm's `gcc` display clocks (`mdss_mdp_clk`, `mdss_ahb_clk`, `mdss_axi_clk`, `mdss_byte0_clk`, `mdss_pclk0_clk`, `mdss_esc0_clk`) or the `MDSS_GDSC` power domain unless they are explicitly bound in the Device Tree.
* **The failure point:** At `late_initcall`, Linux runs `clk_disable_unused()` and `genpd_power_off_unused()`, shutting down `MDSS_GDSC` and gating off the DSI pixel/byte clocks. The `PMI8940` backlight remains ON, but MDP stops transmitting frames to the `OTM1290A` panel.

**Fix (Kernel Command Line + DTS):**
1. Add `clk_ignore_unused pd_ignore_unused` to your `boot.img` kernel command line (`BOARD_KERNEL_CMDLINE` / `pmbootstrap` `deviceinfo_kernel_cmdline`):
   ```text
   lk2nd.pass-simplefb console=tty0 clk_ignore_unused pd_ignore_unused
   ```
2. Explicitly attach the MDSS clocks and power domain to `/chosen/framebuffer` in `linux/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dts` (in [linux](https://github.com/shabababa143-lang/Nokia-2.1-Custom-Linux/tree/main/linux)) so `simpledrm` holds active references to them:
   ```dts
   / {
       chosen {
           #address-cells = <2>;
           #size-cells = <2>;
           ranges;

           framebuffer0: framebuffer@90001000 {
               compatible = "simple-framebuffer";
               reg = <0x0 0x90001000 0x0 0x2a3000>;
               width = <720>;
               height = <1280>;
               stride = <(720 * 3)>;
               format = "r8g8b8";
               clocks = <&gcc GCC_MDSS_AHB_CLK>,
                        <&gcc GCC_MDSS_AXI_CLK>,
                        <&gcc GCC_MDSS_MDP_CLK>,
                        <&gcc GCC_MDSS_BYTE0_CLK>,
                        <&gcc GCC_MDSS_ESC0_CLK>,
                        <&gcc GCC_MDSS_PCLK0_CLK>;
               power-domains = <&gcc MDSS_GDSC>;
               status = "okay";
           };
       };
   };
   ```

---

### 2. Missing `no-map` or Wrong Memory Reservation on `cont-splash@90001000`
If `cont-splash@90001000` in `reserved-memory` lacks `no-map;` (or has a size mismatch with what `lk2nd` configures), two things happen:
* Linux's early page allocator maps `0x90001000` into normal system RAM and zeroes/overwrites the scanout buffer.
* `simpledrm` fails `devm_ioremap_wc()` with `-EBUSY` / `-EINVAL` because the physical region is already mapped as cacheable system RAM (`System RAM` instead of `reserved`), so `/dev/dri/card0` and `/dev/fb0` are never created.

**Fix (DTS `reserved-memory`):**
Ensure `msm8917-nokia-e2m.dts` reserves the exact `0x90001000` region with `no-map;` (and verify `0x2a3000` = `720 × 1280 × 3` vs `0x384000` = `720 × 1280 × 4` if `lk2nd` configured 32-bit `x8r8g8b8`):
```dts
reserved-memory {
    #address-cells = <2>;
    #size-cells = <2>;
    ranges;

    cont_splash_mem: cont-splash@90001000 {
        reg = <0x0 0x90001000 0x0 0x2a3000>;
        no-map;
    };
};
```
*(Note: Also verify in your kernel `.config` that `CONFIG_DRM_SIMPLEDRM=y` and `CONFIG_FB_SIMPLE` is disabled—having both enabled causes a resource conflict where neither binds cleanly.)*

---

### 3. `lk2nd.pass-simplefb` vs `lk2nd` Board DTS Configuration
In [lk2nd](https://github.com/shabababa143-lang/Nokia-2.1-Custom-Linux/tree/main/lk2nd) (`lk2nd/lk2nd/device/dts/msm8952/msm8917-nokia-e2m.dts`), `lk2nd.pass-simplefb` is **not** a Linux kernel parameter—it is a boot argument / DTS property read by `lk2nd` itself when patching the DTB before jumping to the kernel.
* If `lk2nd` was built without `lk2nd,pass-simplefb` in its board DTS (or if `lk2nd` cleared the framebuffer to black on exit from its fastboot menu and `simpledrm` failed to bind), the MDP continues scanning an all-zero buffer.
* **Fix in `lk2nd/lk2nd/device/dts/msm8952/msm8917-nokia-e2m.dts`:** Ensure your `&lk2nd` node explicitly includes `lk2nd,pass-simplefb;` (and if `lk2nd` initializes its own splash/fbcon, verify `DISPLAY_SPLASH_SCREEN=1` is active in the `lk2nd-msm8952` project rules so `target_uninit()` does not reset MDP before jumping to Linux).

---

### 4. Conflict Between `simpledrm` and Partially Enabled `&mdss` / `&dsi0`
If you already added the generated `otm1290a` panel node from [linux-panel-drivers](https://github.com/shabababa143-lang/Nokia-2.1-Custom-Linux/tree/main/linux-panel-drivers) into `msm8917-nokia-e2m.dts` and set `&mdss` and `&dsi0` to `status = "okay"`:
* When the Qualcomm `msm` DRM driver probes, it calls `drm_aperture_remove_conflicting_framebuffers()`, **destroying `simpledrm`**, resetting the MDSS hardware, and attempting to re-initialize the `OTM1290A` panel from scratch.
* If `otm1290a` fails to probe (due to missing `lab`/`ibb` positive/negative LCD bias regulators on `PMI8940`, inverted `reset-gpios`, or missing `vdda`/`vddio` supplies), `simpledrm` has already been torn down and `msm` DRM never brings up `DSI0`—leaving only the backlight on.
* **Fix:** Keep `&mdss` and `&dsi0` set to `status = "disabled"` until `simpledrm` + `tty0` is confirmed working on screen. Once `simpledrm` displays the console, enable `&mdss` and `&dsi0` one step at a time while monitoring `dmesg` over USB SSH.

---

### Quick Verification Over USB SSH
While tethered into Nura (`ssh user@172.16.42.1`), run:
```bash
dmesg | grep -iE "simple-framebuffer|simpledrm|mdss|dsi|otm1290|cont-splash"
ls -l /dev/dri/ /sys/class/graphics/
cat /proc/iomem | grep -i "90001000"
```
* If `90001000` shows up under `System RAM` instead of `reserved`, **Issue #2 (`no-map`)** is blocking `simpledrm`.
* If `simpledrm` probes (`fb0: simpledrmdrmfb`) in `dmesg` and then the screen goes black ~2 seconds later, **Issue #1 (`clk_ignore_unused pd_ignore_unused`)** is gating off the clocks.

If you paste the output of that `dmesg` command or the display/reserved-memory sections of `msm8917-nokia-e2m.dts`, I can give you the exact patch for your DTS and `boot.img`.

