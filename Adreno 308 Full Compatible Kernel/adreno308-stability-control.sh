#!/usr/bin/env bash
# ==============================================================================
# On-Device Adreno 308 Power Stability & Diagnostics Helper (Nokia 2.1 / E2M)
# Safe driver-level power control: uses standard Linux devfreq, cpufreq, and
# runtime PM only. Never forces raw microvolts or overrides PMIC OCP/thermal.
# ==============================================================================

set -euo pipefail

usage() {
	cat <<'EOF'
Usage: sudo ./adreno308-stability-control.sh [COMMAND]

Commands:
  --diagnose       Inspect live GPU rails, OPP corners, power domains, battery voltage, and dmesg
  --apply-stable   Lock GPU runtime PM awake, cap GPU/CPU one step below peak, install Mesa quirk
  --reset          Restore default runtime PM and ondemand/schedutil governors
EOF
}

find_gpu_devfreq() {
	local d
	for d in /sys/class/devfreq/*gpu* /sys/class/devfreq/*1c00000*; do
		if [[ -d "$d" ]]; then
			printf '%s\n' "$d"
			return 0
		fi
	done
	return 1
}

do_diagnose() {
	echo "=== 1. Adreno 308 Firmware Blobs Check ==="
	for fw in a300_pfp.fw a300_pm4.fw; do
		if [[ -f "/lib/firmware/qcom/$fw" || -f "/lib/firmware/$fw" ]]; then
			echo "  [OK] Found $fw"
		else
			echo "  [MISSING] $fw (extract from stock ROM /vendor/firmware/ or install firmware-qcom-adreno-a300)"
		fi
	done

	echo ""
	echo "=== 2. DRM / DSI Status ==="
	for st in /sys/class/drm/card*-*/status; do
		[[ -f "$st" ]] && printf '  %s: %s\n' "$st" "$(cat "$st")"
	done

	echo ""
	echo "=== 3. Battery Voltage (should stay > 3700000 uV under load) ==="
	if [[ -f /sys/class/power_supply/battery/voltage_now ]]; then
		printf '  voltage_now: %s uV\n' "$(cat /sys/class/power_supply/battery/voltage_now)"
	else
		echo "  battery power_supply node not present"
	fi

	echo ""
	echo "=== 4. GPU Power Domain (oxili_gx_gdsc) ==="
	if [[ -r /sys/kernel/debug/pm_genpd/pm_genpd_summary ]]; then
		grep -iE "domain|oxili|gpu|mdss" /sys/kernel/debug/pm_genpd/pm_genpd_summary || true
	else
		echo "  Mount debugfs (mount -t debugfs none /sys/kernel/debug) to inspect pm_genpd_summary"
	fi

	echo ""
	echo "=== 5. Verified Chip-Specific GPU OPP Corners ==="
	if [[ -r /sys/kernel/debug/opp/opp_summary ]]; then
		grep -A 12 -iE "1c00000|gpu" /sys/kernel/debug/opp/opp_summary || true
	else
		echo "  opp_summary unavailable"
	fi

	echo ""
	echo "=== 6. Shared PMIC Rail Summary (vdd_cx / s2) ==="
	if [[ -r /sys/kernel/debug/regulator/regulator_summary ]]; then
		grep -iE "regulator|s2|cx|mx|gfx|gpu|mdss" /sys/kernel/debug/regulator/regulator_summary | head -n 30 || true
	else
		echo "  regulator_summary unavailable"
	fi

	echo ""
	echo "=== 7. Recent Kernel GPU / Regulator Log ==="
	dmesg | grep -iE "msm|drm|adreno|regulator|pmic|hang|bus" | tail -n 30 || true
}

do_apply_stable() {
	if [[ "${EUID:-$(id -u)}" -ne 0 ]]; then
		echo "ERROR: --apply-stable must be run as root (use sudo)." >&2
		exit 1
	fi

	echo "[1/4] Keeping Adreno 308 GPU awake (disabling aggressive runtime PM suspend)..."
	if [[ -w /sys/class/drm/card0/device/power/control ]]; then
		echo on > /sys/class/drm/card0/device/power/control
		echo "  card0 runtime_status: $(cat /sys/class/drm/card0/device/power/runtime_status 2>/dev/null || echo unknown)"
	else
		echo "  [WARN] /sys/class/drm/card0/device/power/control not found"
	fi

	echo "[2/4] Capping GPU devfreq one OPP step below peak (reduces rail-dip sensitivity)..."
	local gpu_df
	if gpu_df="$(find_gpu_devfreq)"; then
		if [[ -r "$gpu_df/available_frequencies" ]]; then
			# Pick the second-highest frequency if at least 2 frequencies exist
			local freqs=()
			read -r -a freqs < <(tr ' ' '\n' < "$gpu_df/available_frequencies" | sort -n | uniq | tr '\n' ' ')
			if ((${#freqs[@]} >= 2)); then
				local target_freq="${freqs[$((${#freqs[@]} - 2))]}"
				echo "$target_freq" > "$gpu_df/max_freq"
				echo "  Set GPU max_freq=${target_freq} Hz (below peak ${freqs[$((${#freqs[@]} - 1))]} Hz)"
			fi
		fi
	else
		echo "  [WARN] GPU devfreq node not found under /sys/class/devfreq/"
	fi

	echo "[3/4] Capping CPU peak frequency to prevent shared-rail current spikes..."
	local cpu_cap="${CPU_MAX_KHZ:-1094400}"
	for f in /sys/devices/system/cpu/cpu*/cpufreq/scaling_max_freq; do
		if [[ -w "$f" ]]; then
			echo "$cpu_cap" > "$f" 2>/dev/null || true
		fi
	done
	echo "  Requested CPU scaling_max_freq=${cpu_cap} kHz"

	echo "[4/4] Installing Freedreno Adreno 308 Mesa quirk (FD_MESA_DEBUG=noblit,inorder)..."
	mkdir -p /etc/profile.d
	cat > /etc/profile.d/adreno308-freedreno.sh <<'EOF'
export FD_MESA_DEBUG="noblit,inorder"
EOF
	chmod 644 /etc/profile.d/adreno308-freedreno.sh
	echo "  Wrote /etc/profile.d/adreno308-freedreno.sh"
}

do_reset() {
	if [[ "${EUID:-$(id -u)}" -ne 0 ]]; then
		echo "ERROR: --reset must be run as root (use sudo)." >&2
		exit 1
	fi
	[[ -w /sys/class/drm/card0/device/power/control ]] && echo auto > /sys/class/drm/card0/device/power/control
	local gpu_df
	if gpu_df="$(find_gpu_devfreq)" && [[ -r "$gpu_df/available_frequencies" ]]; then
		local max_f
		max_f="$(tr ' ' '\n' < "$gpu_df/available_frequencies" | sort -n | tail -n 1)"
		[[ -n "$max_f" ]] && echo "$max_f" > "$gpu_df/max_freq"
	fi
	for d in /sys/devices/system/cpu/cpu*/cpufreq; do
		if [[ -r "$d/cpuinfo_max_freq" && -w "$d/scaling_max_freq" ]]; then
			cat "$d/cpuinfo_max_freq" > "$d/scaling_max_freq" 2>/dev/null || true
		fi
	done
	echo "Restored default GPU runtime PM and CPU/GPU frequency ceilings."
}

case "${1:-}" in
	--diagnose) do_diagnose ;;
	--apply-stable) do_apply_stable ;;
	--reset) do_reset ;;
	*) usage; exit 1 ;;
esac
