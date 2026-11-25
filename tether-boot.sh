#!/usr/bin/env bash
set -e

echo "=================================================="
echo "      Nokia 2.1 Linux Tether Boot Runner         "
echo "=================================================="
echo "[*] Waiting for device in Fastboot mode..."
echo "[*] If phone is in a loop: Hold Power + Vol Down for ~8s to reboot to Fastboot."

while ! fastboot devices 2>/dev/null | grep -q "fastboot"; do
    sleep 1
done

PRODUCT=$(fastboot getvar product 2>&1 | grep "product:" | awk '{print $2}')
echo "[+] Detected device: $PRODUCT"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
LK2ND_IMG="${SCRIPT_DIR}/nura-build/output/lk2nd.img"
BOOT_IMG="${SCRIPT_DIR}/nura-build/output/boot.img"

if [[ "$PRODUCT" == "E2M" || "$PRODUCT" == "dynamo2" ]]; then
    echo "[*] Stage 1: Device is in stock Nokia fastboot ($PRODUCT)."
    echo "[*] Loading lk2nd secondary bootloader into RAM..."
    fastboot boot "$LK2ND_IMG"
    echo "[*] Waiting for lk2nd fastboot interface..."
    sleep 2
    while ! fastboot devices 2>/dev/null | grep -q "fastboot"; do
        sleep 1
    done
    PRODUCT=$(fastboot getvar product 2>&1 | grep "product:" | awk '{print $2}')
    echo "[+] lk2nd active (product: $PRODUCT)"
fi

echo "[*] Stage 2: Tether-booting Nura Linux boot.img (with pmos.stowaway)..."
fastboot boot "$BOOT_IMG"
echo "=================================================="
echo "[+] Boot image successfully sent to device!"
echo "[*] Linux is now booting with stowaway rootfs and active display."
echo "=================================================="
