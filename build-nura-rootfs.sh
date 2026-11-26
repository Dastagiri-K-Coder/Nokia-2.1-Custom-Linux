#!/bin/bash
set -euo pipefail

echo "=================================================="
echo "    Nura Linux Rootfs Builder for Nokia 2.1       "
echo "=================================================="

WORK_DIR="/home/Shaba/Projects/Nokia/nura-build"
ROOTFS="$WORK_DIR/rootfs"
OUTPUT="$WORK_DIR/output"
KEYS_DIR="/tmp/all_keys"
LINUX_DIR="/home/Shaba/Projects/Nokia/linux"
LK2ND_DIR="/home/Shaba/Projects/Nokia/lk2nd"

rm -rf "$ROOTFS"
mkdir -p "$ROOTFS" "$OUTPUT" "$KEYS_DIR"

echo "[1/6] Preparing repository keys..."
tar -xOf /tmp/APKINDEX.tar.gz .SIGN.RSA.build.postmarketos.org.rsa.pub > "$KEYS_DIR/build.postmarketos.org.rsa.pub" 2>/dev/null || true
cp /tmp/test_aarch64/etc/apk/keys/* "$KEYS_DIR/" 2>/dev/null || true

echo "[2/6] Bootstrapping packages into rootfs via apk.static..."
PACKAGES=(
    alpine-base
    busybox
    busybox-openrc
    openrc
    udev
    eudev-openrc
    postmarketos-base
    openssh
    openssh-server-common-openrc
    device-qcom-msm89x7
    linux-postmarketos-qcom-msm89x7
    firmware-qcom-msm89x7
    firmware-qcom-adreno-a300
    soc-qcom-msm89x7
    msm-firmware-loader
    zram-init
    zram-init-openrc
    sudo
    tzdata
    ca-certificates
)

apk.static add --usermode --initdb --arch aarch64 --root "$ROOTFS" \
    --keys-dir "$KEYS_DIR" \
    --allow-untrusted \
    -X http://dl-cdn.alpinelinux.org/alpine/edge/main \
    -X http://dl-cdn.alpinelinux.org/alpine/edge/community \
    -X http://dl-cdn.alpinelinux.org/alpine/edge/testing \
    -X http://mirror.postmarketos.org/postmarketos/master \
    -X http://mirror.postmarketos.org/postmarketos/main \
    "${PACKAGES[@]}"

echo "[3/6] Configuring rootfs via proot (userspace chroot)..."
proot -w / -q qemu-aarch64 -r "$ROOTFS" -0 /bin/busybox sh -c '
    export PATH=/usr/sbin:/usr/bin:/sbin:/bin

    # Clean any stale busybox symlinks and install into standard FHS paths without shadowing real binaries
    for d in /bin /sbin /usr/bin /usr/sbin; do
        for f in "$d"/*; do
            if [ -L "$f" ] && [ "$(/bin/busybox readlink "$f")" = "/bin/busybox" ]; then
                /bin/busybox rm -f "$f"
            fi
        done
    done
    /bin/busybox --install -s

    # Ensure msm-firmware-loader scripts exist at paths expected by OpenRC unit and create mountpoint
    if [ -f /usr/bin/msm-firmware-loader.sh ] && [ ! -e /usr/sbin/msm-firmware-loader.sh ]; then
        ln -s /usr/bin/msm-firmware-loader.sh /usr/sbin/msm-firmware-loader.sh
    fi
    if [ -f /usr/bin/msm-firmware-loader-unpack.sh ] && [ ! -e /usr/sbin/msm-firmware-loader-unpack.sh ]; then
        ln -s /usr/bin/msm-firmware-loader-unpack.sh /usr/sbin/msm-firmware-loader-unpack.sh
    fi
    if [ -f /etc/init.d/msm-firmware-loader ] && ! grep -q "mkdir -p /run/msm-firmware-loader" /etc/init.d/msm-firmware-loader; then
        sed -i 's|/usr/sbin/msm-firmware-loader.sh|mkdir -p /run/msm-firmware-loader\n\t/usr/sbin/msm-firmware-loader.sh|' /etc/init.d/msm-firmware-loader
    fi

    # Hostname
    echo "nokia-e2m" > /etc/hostname
    echo "127.0.0.1 nokia-e2m localhost" > /etc/hosts

    # User setup
    id user >/dev/null 2>&1 || adduser -D -s /bin/sh -g "Nura User" user
    echo "user:147147" | chpasswd
    echo "root:147147" | chpasswd
    addgroup user wheel 2>/dev/null || true
    mkdir -p /etc/sudoers.d
    echo "%wheel ALL=(ALL:ALL) ALL" > /etc/sudoers.d/wheel
    chmod 0440 /etc/sudoers.d/wheel

    # SSH password auth
    if [ -f /etc/ssh/sshd_config ]; then
        sed -i "s/^#PasswordAuthentication.*/PasswordAuthentication yes/" /etc/ssh/sshd_config
    fi

    # USB networking (usb0) + unudhcpd server IP
    mkdir -p /etc/network /etc/conf.d
    cat << NETEOF > /etc/network/interfaces
auto lo
iface lo inet loopback

auto usb0
iface usb0 inet static
    address 172.16.42.1/24
    pre-up ip addr flush dev usb0 || true
NETEOF

    cat << DHCPEOF > /etc/conf.d/unudhcpd
UNUDHCPD_SERVER="172.16.42.1"
UNUDHCPD_CLIENT="172.16.42.2"
DHCPEOF

    if [ -f /etc/init.d/unudhcpd ] && [ ! -e /etc/init.d/unudhcpd.usb0 ]; then
        ln -s unudhcpd /etc/init.d/unudhcpd.usb0
    fi

    # Inittab
    sed -i "s/#ttyMSM0/ttyMSM0/g" /etc/inittab || true
    grep -q "ttyMSM0::respawn:" /etc/inittab || echo "ttyMSM0::respawn:/sbin/getty -L 115200 ttyMSM0 vt100" >> /etc/inittab

    # Enable essential services
    for svc in devfs dmesg procfs sysfs cgroups msm-firmware-loader udev udev-trigger; do
        [ -e "/etc/init.d/$svc" ] && rc-update add "$svc" sysinit
    done
    for svc in bootmisc hostname sysctl modules fsck root localmount loopback networking swclock; do
        [ -e "/etc/init.d/$svc" ] && rc-update add "$svc" boot
    done
    for svc in sshd zram-init unudhcpd.usb0 local; do
        [ -e "/etc/init.d/$svc" ] && rc-update add "$svc" default
    done

    mkdir -p /etc/local.d
    cat << UNBLANKEOF > /etc/local.d/unblank.start
#!/bin/sh
printf '\033[9;0]' > /dev/tty1
echo 0 > /sys/class/graphics/fb0/blank 2>/dev/null || true
UNBLANKEOF
    chmod 0755 /etc/local.d/unblank.start
    for svc in killprocs mount-ro savecache; do
        [ -e "/etc/init.d/$svc" ] && rc-update add "$svc" shutdown
    done

    # ZRAM swap tuning for 1GB RAM Nokia 2.1
    cat << EOF > /etc/conf.d/zram-init
# ZRAM configuration for Nokia 2.1 (1GB RAM)
num_devices=1
type0=swap
size0=1024
algorithm0=zstd
EOF
'

echo "[4/6] Installing Nokia 2.1 DTB and display driver overlay..."
mkdir -p "$ROOTFS/boot/dtbs/qcom" "$ROOTFS/boot/extlinux"
cp "$LINUX_DIR/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dtb" "$ROOTFS/boot/dtbs/qcom/"
cp "$LINUX_DIR/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dtb" "$ROOTFS/boot/dtbs/"
cp "$LINUX_DIR/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dtb" "$ROOTFS/boot/"

# Overlay compiled panel driver modules
MOD_DIR=$(find "$ROOTFS/usr/lib/modules" -maxdepth 1 -mindepth 1 -type d | head -n 1)
if [ -n "$MOD_DIR" ]; then
    PANEL_DEST="$MOD_DIR/kernel/drivers/gpu/drm/panel/msm89x7-generated"
    mkdir -p "$PANEL_DEST"
    cp "$LINUX_DIR/drivers/gpu/drm/panel/msm89x7-generated"/panel-nokia-e2m-otm1290a*.ko* "$PANEL_DEST/" 2>/dev/null || true
    proot -w / -q qemu-aarch64 -r "$ROOTFS" -0 /bin/sh -c "export PATH=/usr/sbin:/usr/bin:/sbin:/bin; depmod -a $(basename "$MOD_DIR")" 2>/dev/null || true
fi

# Ensure USB gadget modules are configured for initramfs
if [ -f "$ROOTFS/usr/lib/modules/initramfs.load" ]; then
    for mod in libcomposite usb_f_ncm usb_f_rndis usb_f_mass_storage; do
        grep -qxF "$mod" "$ROOTFS/usr/lib/modules/initramfs.load" || echo "$mod" >> "$ROOTFS/usr/lib/modules/initramfs.load"
    done
fi

# extlinux.conf for lk2nd autoboot
cat << EOF > "$ROOTFS/boot/extlinux/extlinux.conf"
timeout 30
default nura-linux

label nura-linux
    menu label Nura Linux (PostmarketOS Mainline)
    linux /boot/vmlinuz
    initrd /boot/initramfs
    fdt /boot/dtbs/qcom/msm8917-nokia-e2m.dtb
    append console=ttyMSM0,115200 console=tty0 lk2nd.pass-simplefb clk_ignore_unused pd_ignore_unused consoleblank=0 pmos.stowaway module_blacklist=msm root=LABEL=pmOS_root rootwait rw quiet sdhci-msm.debug_level=1 mmc_core.use_spi_crc=0
EOF

echo "[5/6] Generating ext4 rootfs image..."
ROOTFS_IMG="$OUTPUT/nura-rootfs.img"
rm -f "$ROOTFS_IMG"
# 1.2 GB size, formatted via fakeroot so root:root ownership and setuid bits are preserved
fakeroot sh -c '
    chown -R 0:0 "'"$ROOTFS"'"
    [ -d "'"$ROOTFS"'/home/user" ] && chown -R 1000:1000 "'"$ROOTFS"'/home/user"
    chmod 0755 "'"$ROOTFS"'/var/empty" 2>/dev/null || true
    chmod 4755 "'"$ROOTFS"'/usr/bin/sudo" "'"$ROOTFS"'/bin/busybox" 2>/dev/null || true
    chmod 0440 "'"$ROOTFS"'/etc/sudoers" "'"$ROOTFS"'/etc/sudoers.d/"* 2>/dev/null || true
    chmod 0640 "'"$ROOTFS"'/etc/shadow" 2>/dev/null || true
    chmod 1777 "'"$ROOTFS"'/tmp" 2>/dev/null || true
    /sbin/mkfs.ext4 -F -O ^metadata_csum -L "pmOS_root" -d "'"$ROOTFS"'" "'"$ROOTFS_IMG"'" 1200M
'

echo "[6/6] Packaging tether-bootable Android boot image..."
BOOT_IMG="$OUTPUT/boot.img"
KERNEL_BIN=$(find "$ROOTFS/boot" -name "vmlinuz" | head -n 1)
INITRAMFS_BIN=$(find "$ROOTFS/boot" -name "initramfs" | head -n 1)
DTB_BIN="$ROOTFS/boot/dtbs/qcom/msm8917-nokia-e2m.dtb"

if [ -f "$KERNEL_BIN" ] && [ -f "$INITRAMFS_BIN" ]; then
    cat "$KERNEL_BIN" "$DTB_BIN" > /tmp/kernel-dtb
    cat << EOF > /tmp/bootimg.cfg
bootsize = 0x2000000
pagesize = 2048
kerneladdr = 0x80008000
ramdiskaddr = 0x81000000
secondaddr = 0x80f00000
tagsaddr = 0x80000100
name = Nura-E2M
cmdline = console=ttyMSM0,115200 console=tty0 lk2nd.pass-simplefb clk_ignore_unused pd_ignore_unused consoleblank=0 pmos.stowaway module_blacklist=msm root=LABEL=pmOS_root rootwait rw sdhci-msm.debug_level=1 mmc_core.use_spi_crc=0
EOF
    abootimg --create "$BOOT_IMG" -f /tmp/bootimg.cfg -k /tmp/kernel-dtb -r "$INITRAMFS_BIN" || true
fi

echo "=================================================="
echo "    NURA LINUX BUILD FOR NOKIA 2.1 COMPLETE!      "
echo "=================================================="
ls -lh "$OUTPUT"
ls -lh "$LK2ND_DIR/build-lk2nd-msm8952/lk2nd.img"
