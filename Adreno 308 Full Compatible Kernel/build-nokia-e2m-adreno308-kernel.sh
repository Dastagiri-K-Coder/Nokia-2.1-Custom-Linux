#!/usr/bin/env bash
# ==============================================================================
# Build Script: Adreno 308 Full Compatible Kernel for Nokia 2.1 (E2M / MSM8917)
# Source Repo:  https://github.com/Dastagiri-K-Coder/Nokia-2.1-Custom-Linux
# Upstream Base: https://github.com/msm89x7-mainline/linux (msm89x7/7.1.3)
#
# Builds a single, ABI-matched set of:
#   - Image.gz
#   - qcom/msm8917-nokia-e2m.dtb
#   - modules.tar.gz (eliminates vermagic mismatches with Nura rootfs)
# ==============================================================================

set -euo pipefail

REPO_URL="${REPO_URL:-https://github.com/Dastagiri-K-Coder/Nokia-2.1-Custom-Linux.git}"
UPSTREAM_URL="${UPSTREAM_URL:-https://github.com/msm89x7-mainline/linux.git}"
UPSTREAM_BRANCH="${UPSTREAM_BRANCH:-msm89x7/7.1.3}"
WORK_DIR="${WORK_DIR:-$PWD/nokia21-adreno308-build}"
OUT_DIR="${OUT_DIR:-$WORK_DIR/out}"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

export ARCH="arm64"
export CROSS_COMPILE="${CROSS_COMPILE:-aarch64-linux-gnu-}"
JOBS="${JOBS:-$(nproc)}"

log() { printf '\n[adreno308-build] %s\n' "$*"; }

check_deps() {
	log "Checking host build dependencies..."
	local missing=()
	for tool in git make bc bison flex dtc "${CROSS_COMPILE}gcc" tar gzip; do
		if ! command -v "$tool" >/dev/null 2>&1; then
			missing+=("$tool")
		fi
	done
	if ((${#missing[@]} > 0)); then
		printf 'ERROR: Missing required tools: %s\n' "${missing[*]}" >&2
		printf 'Install on Debian/Ubuntu with:\n' >&2
		printf '  sudo apt-get update && sudo apt-get install -y git build-essential bc bison flex libssl-dev libelf-dev device-tree-compiler gcc-aarch64-linux-gnu\n' >&2
		exit 1
	fi
}

prepare_sources() {
	mkdir -p "$WORK_DIR" "$OUT_DIR"
	if [[ ! -d "$WORK_DIR/Nokia-2.1-Custom-Linux/.git" ]]; then
		log "Cloning Nokia-2.1-Custom-Linux repository..."
		git clone --depth=1 "$REPO_URL" "$WORK_DIR/Nokia-2.1-Custom-Linux"
	else
		log "Updating existing Nokia-2.1-Custom-Linux repository..."
		git -C "$WORK_DIR/Nokia-2.1-Custom-Linux" pull --ff-only || true
	fi

	KERNEL_DIR="$WORK_DIR/Nokia-2.1-Custom-Linux/linux"
	if [[ ! -f "$KERNEL_DIR/Makefile" ]]; then
		log "Local linux/ tree not populated; cloning upstream msm89x7-mainline ($UPSTREAM_BRANCH)..."
		git clone --depth=1 --branch "$UPSTREAM_BRANCH" "$UPSTREAM_URL" "$KERNEL_DIR"
	fi
}

apply_adreno308_patches() {
	local dts_dir="$KERNEL_DIR/arch/arm64/boot/dts/qcom"
	local e2m_dts="$dts_dir/msm8917-nokia-e2m.dts"
	local dtsi_src="$SCRIPT_DIR/msm8917-nokia-e2m-adreno308.dtsi"

	if [[ -f "$dtsi_src" && -d "$dts_dir" ]]; then
		log "Installing msm8917-nokia-e2m-adreno308.dtsi..."
		cp "$dtsi_src" "$dts_dir/msm8917-nokia-e2m-adreno308.dtsi"
		if [[ -f "$e2m_dts" ]] && ! grep -q 'msm8917-nokia-e2m-adreno308.dtsi' "$e2m_dts"; then
			printf '\n#include "msm8917-nokia-e2m-adreno308.dtsi"\n' >> "$e2m_dts"
			log "Appended #include \"msm8917-nokia-e2m-adreno308.dtsi\" to msm8917-nokia-e2m.dts"
		fi
	fi
}

configure_kernel() {
	log "Configuring kernel for MSM8917 / Adreno 308..."
	local build_obj="$WORK_DIR/build-obj"
	mkdir -p "$build_obj"

	if [[ -f "$KERNEL_DIR/arch/arm64/configs/msm89x7_defconfig" ]]; then
		make -C "$KERNEL_DIR" O="$build_obj" msm89x7_defconfig
	else
		make -C "$KERNEL_DIR" O="$build_obj" defconfig
	fi

	if [[ -f "$SCRIPT_DIR/adreno308_nokia_e2m.config" ]]; then
		log "Merging adreno308_nokia_e2m.config fragment..."
		KCONFIG_CONFIG="$build_obj/.config" \
			"$KERNEL_DIR/scripts/kconfig/merge_config.sh" -m -O "$build_obj" \
			"$build_obj/.config" "$SCRIPT_DIR/adreno308_nokia_e2m.config"
		make -C "$KERNEL_DIR" O="$build_obj" olddefconfig
	fi

	# Verify critical Adreno 308 / RPM / Interconnect options
	for sym in CONFIG_DRM_MSM CONFIG_QCOM_SMD_RPM CONFIG_QCOM_RPMPD CONFIG_INTERCONNECT_QCOM_MSM8917 CONFIG_PM_DEVFREQ; do
		if grep -q "^${sym}=[ym]" "$build_obj/.config"; then
			printf '  [OK] %s enabled\n' "$sym"
		else
			printf '  [WARN] %s not set in final .config (verify upstream Kconfig name)\n' "$sym"
		fi
	done
}

build_and_package() {
	local build_obj="$WORK_DIR/build-obj"
	local mod_stage="$WORK_DIR/modules-stage"
	rm -rf "$mod_stage"
	mkdir -p "$mod_stage" "$OUT_DIR"

	log "Compiling Image.gz, modules, and qcom/msm8917-nokia-e2m.dtb using $JOBS jobs..."
	make -C "$KERNEL_DIR" O="$build_obj" -j"$JOBS" Image.gz modules qcom/msm8917-nokia-e2m.dtb

	log "Installing matched kernel modules..."
	make -C "$KERNEL_DIR" O="$build_obj" INSTALL_MOD_PATH="$mod_stage" modules_install

	local kver
	kver="$(make -s -C "$KERNEL_DIR" O="$build_obj" kernelrelease)"

	cp "$build_obj/arch/arm64/boot/Image.gz" "$OUT_DIR/Image.gz-${kver}"
	cp "$build_obj/arch/arm64/boot/dts/qcom/msm8917-nokia-e2m.dtb" "$OUT_DIR/msm8917-nokia-e2m-${kver}.dtb"
	cp "$build_obj/.config" "$OUT_DIR/config-${kver}"
	tar -czf "$OUT_DIR/modules-${kver}.tar.gz" -C "$mod_stage" lib/modules

	# Generate Freedreno Adreno 308 quirks drop-in for target rootfs
	cat > "$OUT_DIR/adreno308-freedreno.sh" <<'EOF'
# Adreno 308 (MSM8917) Mesa Freedreno stability quirk (Nura Wiki / mesa!10207)
export FD_MESA_DEBUG="noblit,inorder"
EOF

	log "Build complete! Artifacts written to: $OUT_DIR"
	ls -lh "$OUT_DIR"
}

main() {
	check_deps
	prepare_sources
	apply_adreno308_patches
	configure_kernel
	build_and_package
}

main "$@"
