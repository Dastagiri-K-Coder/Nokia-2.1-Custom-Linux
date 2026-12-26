#!/bin/bash
set -euo pipefail

echo "=================================================="
echo "    Nura Linux Rootfs Builder for Nokia 2.1       "
echo "=================================================="

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
WORK_DIR="$SCRIPT_DIR/nura-build"
ROOTFS="$WORK_DIR/rootfs"
OUTPUT="$WORK_DIR/output"
KEYS_DIR="$WORK_DIR/keys"
APK_STATIC="${APK_STATIC:-$(command -v apk.static || echo "$WORK_DIR/apk.static")}"
LINUX_DIR="$SCRIPT_DIR/linux"
LK2ND_DIR="$SCRIPT_DIR/lk2nd"

if [ ! -x "$APK_STATIC" ]; then
    echo "ERROR: apk.static not found at $APK_STATIC" >&2
    exit 1
fi

if [ "${SKIP_BOOTSTRAP:-0}" != "1" ]; then
    rm -rf "$ROOTFS"
    mkdir -p "$ROOTFS" "$OUTPUT" "$KEYS_DIR"

    echo "[1/6] Preparing repository keys..."
    if [ -f /tmp/APKINDEX.tar.gz ]; then
        tar -xOf /tmp/APKINDEX.tar.gz .SIGN.RSA.build.postmarketos.org.rsa.pub > "$KEYS_DIR/build.postmarketos.org.rsa.pub" 2>/dev/null || true
    fi
    cp /tmp/test_aarch64/etc/apk/keys/* "$KEYS_DIR/" 2>/dev/null || true
    mkdir -p "$ROOTFS/etc/apk/keys"
    cp -a "$KEYS_DIR/"* "$ROOTFS/etc/apk/keys/" 2>/dev/null || true

    echo "[2/6] Bootstrapping packages into rootfs via apk.static..."
    PACKAGES=(
        alpine-base
        busybox
        busybox-openrc
        openrc
        udev
        eudev-openrc
        postmarketos-base
        postmarketos-ui-phosh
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
        megapixels
        postprocessd-megapixels
        libraw-tools
        imagemagick
        exiftool
        libcamera-tools
        v4l-utils
        thunar
        thunar-archive-plugin
        file-roller
        gvfs
        gvfs-mtp
        portfolio
        blueman
        mpv
        celluloid
        mpg123
    )

    "$APK_STATIC" add --usermode --no-scripts --initdb --arch aarch64 --root "$ROOTFS" \
        --keys-dir "$KEYS_DIR" \
        --allow-untrusted \
        -X http://dl-cdn.alpinelinux.org/alpine/edge/main \
        -X http://dl-cdn.alpinelinux.org/alpine/edge/community \
        -X http://dl-cdn.alpinelinux.org/alpine/edge/testing \
        -X http://mirror.postmarketos.org/postmarketos/master \
        -X http://mirror.postmarketos.org/postmarketos/main \
        "${PACKAGES[@]}"

    mkdir -p "$ROOTFS/etc/apk"
    cat << REPOEOF > "$ROOTFS/etc/apk/repositories"
http://dl-cdn.alpinelinux.org/alpine/edge/main
http://dl-cdn.alpinelinux.org/alpine/edge/community
http://dl-cdn.alpinelinux.org/alpine/edge/testing
http://mirror.postmarketos.org/postmarketos/master
http://mirror.postmarketos.org/postmarketos/main
REPOEOF
fi

echo "[3/6] Configuring rootfs via proot (userspace chroot)..."
proot -w / -q qemu-aarch64 -r "$ROOTFS" -0 /bin/busybox sh << 'CHROOTEOF'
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
    [ -x /usr/bin/merge-usr ] && [ ! -L /lib ] && /usr/bin/merge-usr >/dev/null 2>&1 || true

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

    # Run deferred apk package scripts and sysusers BEFORE user group overrides
    if [ -f /usr/lib/apk/db/scripts.tar.gz ]; then
        mkdir -p /tmp/apk_scripts /run /var/run
        tar -xzf /usr/lib/apk/db/scripts.tar.gz -C /tmp/apk_scripts
        for scr in /tmp/apk_scripts/*.pre-install /tmp/apk_scripts/*.post-install; do
            [ -f "$scr" ] && sh "$scr" >/dev/null 2>&1 || true
        done
        command -v systemd-sysusers >/dev/null 2>&1 && systemd-sysusers >/dev/null 2>&1 || true
        command -v systemd-tmpfiles >/dev/null 2>&1 && systemd-tmpfiles --create >/dev/null 2>&1 || true
        rm -rf /tmp/apk_scripts
    fi

    # Hostname
    echo "nokia-e2m" > /etc/hostname
    echo "127.0.0.1 nokia-e2m localhost" > /etc/hosts

    # User setup
    id user >/dev/null 2>&1 || adduser -D -s /bin/sh -g "Nura User" user
    echo "user:147147" | chpasswd
    echo "root:147147" | chpasswd
    for grp in wheel audio input video netdev plugdev feedbackd; do
        addgroup user "$grp" 2>/dev/null || true
    done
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
    for svc in bootmisc hostname sysctl modules fsck root localmount loopback networking swclock msm-firmware-loader-unpack; do
        [ -e "/etc/init.d/$svc" ] && rc-update add "$svc" boot
    done
    for svc in dbus bluetooth wpa_supplicant networkmanager chronyd elogind greetd iio-sensor-proxy openrc-settingsd q6voiced rfkill sleep-inhibitor sshd zram-init unudhcpd.usb0 local; do
        [ -e "/etc/init.d/$svc" ] && rc-update add "$svc" default
    done

    # Disable unused MPSS QRTR services (no modem remoteproc in DTS) to avoid 45s boot stall
    for svc in rmtfs msm-modem-uim-selection msm-modem-wwan-port modem-gnss; do
        rc-update del "$svc" default 2>/dev/null || true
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

    # Adreno 308 Mesa Freedreno & GTK stability quirks
    mkdir -p /etc/profile.d
    cat << 'ADRENOEOF' > /etc/profile.d/adreno-quirks.sh
export GSK_RENDERER=cairo
export FD_MESA_DEBUG="noblit,inorder"
ADRENOEOF
    chmod 0644 /etc/profile.d/adreno-quirks.sh
    touch /etc/environment
    grep -q '^GSK_RENDERER=' /etc/environment || echo 'GSK_RENDERER=cairo' >> /etc/environment
    grep -q '^FD_MESA_DEBUG=' /etc/environment || echo 'FD_MESA_DEBUG=noblit,inorder' >> /etc/environment

    # Run deferred desktop/GL/DBus/MIME/icon caches in userspace chroot
    command -v dbus-uuidgen >/dev/null 2>&1 && [ ! -s /etc/machine-id ] && dbus-uuidgen --ensure=/etc/machine-id || true
    command -v update-ca-certificates >/dev/null 2>&1 && update-ca-certificates >/dev/null 2>&1 || true
    command -v update-mime-database >/dev/null 2>&1 && [ -d /usr/share/mime ] && update-mime-database /usr/share/mime >/dev/null 2>&1 || true
    command -v glib-compile-schemas >/dev/null 2>&1 && [ -d /usr/share/glib-2.0/schemas ] && glib-compile-schemas /usr/share/glib-2.0/schemas || true
    command -v gdk-pixbuf-query-loaders >/dev/null 2>&1 && gdk-pixbuf-query-loaders --update-cache 2>/dev/null || true
    command -v gio-querymodules >/dev/null 2>&1 && [ -d /usr/lib/gio/modules ] && gio-querymodules /usr/lib/gio/modules || true
    command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database -q /usr/share/applications || true
    for icondir in /usr/share/icons/*; do
        [ -f "$icondir/index.theme" ] || continue
        command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -q "$icondir" 2>/dev/null || true
        command -v gtk4-update-icon-cache >/dev/null 2>&1 && gtk4-update-icon-cache -q "$icondir" 2>/dev/null || true
    done
    command -v fc-cache >/dev/null 2>&1 && fc-cache -s >/dev/null 2>&1 || true
CHROOTEOF

echo "[4/6] Installing Nokia 2.1 DTB, overlay configs, and display driver overlay..."
if [ -d "$SCRIPT_DIR/overlay" ]; then
    cp -a "$SCRIPT_DIR/overlay/." "$ROOTFS/"
    proot -w / -q qemu-aarch64 -r "$ROOTFS" -0 /bin/sh -c "export PATH=/usr/sbin:/usr/bin:/sbin:/bin; command -v glib-compile-schemas >/dev/null 2>&1 && glib-compile-schemas /usr/share/glib-2.0/schemas; command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database -q /usr/share/applications" 2>/dev/null || true
fi
mkdir -p "$ROOTFS/boot/dtbs/qcom" "$ROOTFS/boot/extlinux"
if [ -f "$LINUX_DIR/arch/arm64/boot/Image.gz" ]; then
    cp "$LINUX_DIR/arch/arm64/boot/Image.gz" "$ROOTFS/boot/vmlinuz"
fi
[ -f "$LINUX_DIR/System.map" ] && cp "$LINUX_DIR/System.map" "$ROOTFS/boot/System.map"
[ -f "$LINUX_DIR/.config" ] && cp "$LINUX_DIR/.config" "$ROOTFS/boot/config"
cp "$LINUX_DIR/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dtb" "$ROOTFS/boot/dtbs/qcom/"
cp "$LINUX_DIR/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dtb" "$ROOTFS/boot/dtbs/"
cp "$LINUX_DIR/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dtb" "$ROOTFS/boot/"
if [ ! -f "$ROOTFS/boot/initramfs" ] && [ -f "$WORK_DIR/initramfs" ]; then
    cp "$WORK_DIR/initramfs" "$ROOTFS/boot/initramfs"
fi

# Install full ABI-matched kernel module tree compiled alongside local Image.gz
MOD_DIR=$(find "$ROOTFS/usr/lib/modules" -maxdepth 1 -mindepth 1 -type d | head -n 1)
if [ -n "$MOD_DIR" ] && [ -d "$LINUX_DIR/drivers" ]; then
    rm -rf "$MOD_DIR/kernel" "$MOD_DIR/build" "$MOD_DIR/source"
    make -C "$LINUX_DIR" ARCH=arm64 LLVM=-19 INSTALL_MOD_STRIP=1 INSTALL_MOD_PATH="$ROOTFS/usr" modules_install -j"$(nproc)"
    rm -f "$MOD_DIR/build" "$MOD_DIR/source"
    proot -w / -q qemu-aarch64 -r "$ROOTFS" -0 /bin/sh -c "export PATH=/usr/sbin:/usr/bin:/sbin:/bin; ldconfig 2>/dev/null || true; depmod -a $(basename "$MOD_DIR")" 2>/dev/null || true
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
    append console=ttyMSM0,115200 console=tty0 lk2nd.pass-simplefb consoleblank=0 pmos.stowaway root=LABEL=pmOS_root rootwait rw quiet sdhci-msm.debug_level=1 mmc_core.use_spi_crc=0
EOF

echo "[5/6] Generating ext4 rootfs image..."
ROOTFS_IMG="$OUTPUT/nura-rootfs.img"
rm -f "$ROOTFS_IMG"
ROOTFS_USED_MB=$(du -sm "$ROOTFS" | awk '{print $1}')
ROOTFS_MB=$((ROOTFS_USED_MB + 600))
[ "$ROOTFS_MB" -lt 2200 ] && ROOTFS_MB=2200
echo "      Rootfs size: ${ROOTFS_USED_MB} MiB -> image ${ROOTFS_MB} MiB"
# Formatted via fakeroot so root:root ownership, system daemons, and setuid bits are preserved
ROOTFS_PASSWD="$ROOTFS/etc/passwd"
ROOTFS_GROUP="$ROOTFS/etc/group"
get_uid() { awk -F: -v u="$1" '$1==u{print $3; exit}' "$ROOTFS_PASSWD"; }
get_gid() { awk -F: -v g="$1" '$1==g{print $3; exit}' "$ROOTFS_GROUP"; }
MBUS_GID=$(get_gid messagebus)
SHADOW_GID=$(get_gid shadow)
GREETD_UID=$(get_uid greetd); GREETD_GID=$(get_gid greetd)
POLKIT_UID=$(get_uid polkitd); POLKIT_GID=$(get_gid polkitd)
CHRONY_UID=$(get_uid chrony); CHRONY_GID=$(get_gid chrony)
COLORD_UID=$(get_uid colord); COLORD_GID=$(get_gid colord)
GEOCLUE_UID=$(get_uid geoclue); GEOCLUE_GID=$(get_gid geoclue)

fakeroot sh -c '
    chown -R 0:0 "'"$ROOTFS"'"
    [ -d "'"$ROOTFS"'/home/user" ] && chown -R 1000:1000 "'"$ROOTFS"'/home/user"
    [ -n "'"$MBUS_GID"'" ] && [ -f "'"$ROOTFS"'/usr/libexec/dbus-daemon-launch-helper" ] && { chown 0:"'"$MBUS_GID"'" "'"$ROOTFS"'/usr/libexec/dbus-daemon-launch-helper" 2>/dev/null || true; chmod 4750 "'"$ROOTFS"'/usr/libexec/dbus-daemon-launch-helper"; }
    [ -n "'"$SHADOW_GID"'" ] && [ -f "'"$ROOTFS"'/etc/shadow" ] && chown 0:"'"$SHADOW_GID"'" "'"$ROOTFS"'/etc/shadow" 2>/dev/null || true
    [ -n "'"$SHADOW_GID"'" ] && [ -f "'"$ROOTFS"'/usr/sbin/unix_chkpwd" ] && { chown 0:"'"$SHADOW_GID"'" "'"$ROOTFS"'/usr/sbin/unix_chkpwd" 2>/dev/null || true; chmod 2755 "'"$ROOTFS"'/usr/sbin/unix_chkpwd"; }
    [ -n "'"$GREETD_UID"'" ] && [ -d "'"$ROOTFS"'/var/lib/greetd" ] && { chown -R "'"$GREETD_UID:$GREETD_GID"'" "'"$ROOTFS"'/var/lib/greetd" 2>/dev/null || true; chmod 0750 "'"$ROOTFS"'/var/lib/greetd"; }
    [ -n "'"$POLKIT_GID"'" ] && [ -d "'"$ROOTFS"'/etc/polkit-1/rules.d" ] && { chown -R 0:"'"$POLKIT_GID"'" "'"$ROOTFS"'/etc/polkit-1/rules.d" 2>/dev/null || true; chmod 0750 "'"$ROOTFS"'/etc/polkit-1/rules.d"; chmod 0640 "'"$ROOTFS"'/etc/polkit-1/rules.d/"* 2>/dev/null || true; }
    [ -n "'"$POLKIT_UID"'" ] && [ -d "'"$ROOTFS"'/usr/share/polkit-1/rules.d" ] && chown "'"$POLKIT_UID:$POLKIT_GID"'" "'"$ROOTFS"'/usr/share/polkit-1/rules.d" 2>/dev/null || true
    [ -n "'"$CHRONY_UID"'" ] && [ -d "'"$ROOTFS"'/var/lib/chrony" ] && chown -R "'"$CHRONY_UID:$CHRONY_GID"'" "'"$ROOTFS"'/var/lib/chrony" 2>/dev/null || true
    [ -n "'"$COLORD_UID"'" ] && [ -d "'"$ROOTFS"'/var/lib/colord" ] && chown -R "'"$COLORD_UID:$COLORD_GID"'" "'"$ROOTFS"'/var/lib/colord" 2>/dev/null || true
    [ -n "'"$GEOCLUE_UID"'" ] && [ -d "'"$ROOTFS"'/var/lib/geoclue" ] && chown -R "'"$GEOCLUE_UID:$GEOCLUE_GID"'" "'"$ROOTFS"'/var/lib/geoclue" 2>/dev/null || true
    chmod 0755 "'"$ROOTFS"'/var/empty" 2>/dev/null || true
    chmod 4755 "'"$ROOTFS"'/usr/bin/sudo" "'"$ROOTFS"'/bin/busybox" "'"$ROOTFS"'/usr/bin/passwd" "'"$ROOTFS"'/usr/bin/su" "'"$ROOTFS"'/usr/bin/chfn" "'"$ROOTFS"'/usr/bin/chsh" "'"$ROOTFS"'/usr/bin/newgrp" "'"$ROOTFS"'/usr/bin/gpasswd" "'"$ROOTFS"'/usr/bin/chage" "'"$ROOTFS"'/usr/bin/mount" "'"$ROOTFS"'/usr/bin/umount" "'"$ROOTFS"'/usr/bin/fusermount3" "'"$ROOTFS"'/usr/bin/pkexec" 2>/dev/null || true
    chmod 0440 "'"$ROOTFS"'/etc/sudoers" "'"$ROOTFS"'/etc/sudoers.d/"* 2>/dev/null || true
    chmod 0755 "'"$ROOTFS"'/usr/local/bin/"* 2>/dev/null || true
    chmod 0640 "'"$ROOTFS"'/etc/shadow" 2>/dev/null || true
    chmod 1777 "'"$ROOTFS"'/tmp" 2>/dev/null || true
    /sbin/mkfs.ext4 -F -O ^metadata_csum -L "pmOS_root" -d "'"$ROOTFS"'" "'"$ROOTFS_IMG"'" "'"${ROOTFS_MB}M"'"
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
cmdline = console=ttyMSM0,115200 console=tty0 lk2nd.pass-simplefb consoleblank=0 pmos.stowaway root=LABEL=pmOS_root rootwait rw sdhci-msm.debug_level=1 mmc_core.use_spi_crc=0
EOF
    abootimg --create "$BOOT_IMG" -f /tmp/bootimg.cfg -k /tmp/kernel-dtb -r "$INITRAMFS_BIN" || true
fi

(
    cd "$OUTPUT"
    rm -f SHA256SUMS.txt
    sha256sum boot.img lk2nd.img nura-rootfs.img > SHA256SUMS.txt
)

echo "=================================================="
echo "    NURA LINUX BUILD FOR NOKIA 2.1 COMPLETE!      "
echo "=================================================="
ls -lh "$OUTPUT"
ls -lh "$LK2ND_DIR/build-lk2nd-msm8952/lk2nd.img"
