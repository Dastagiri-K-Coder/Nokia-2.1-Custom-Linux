#!/usr/bin/env bash
# Power off Nokia 2.1 via lk2nd tether boot
set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

echo "[*] Waiting for device in Fastboot mode..."
fastboot wait-for-device

PRODUCT=$(fastboot getvar product 2>&1 | grep "product:" | awk '{print $2}')
echo "[*] Detected fastboot product: $PRODUCT"

if [[ "$PRODUCT" == "E2M" ]]; then
    echo "[*] Booting lk2nd temporarily to execute poweroff..."
    fastboot boot "$SCRIPT_DIR/nura-build/output/lk2nd.img"
    sleep 3
    echo "[*] Waiting for lk2nd fastboot..."
    fastboot wait-for-device
fi

echo "[*] Sending poweroff command..."
fastboot oem poweroff 2>/dev/null || echo "[!] Poweroff command sent."
echo "[+] Device should now be powered off."
