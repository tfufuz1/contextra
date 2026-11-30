#!/usr/bin/env bash
# Thermoschutz- und Performance-Werkzeug für AMD Ryzen 5 3500U + Radeon Vega 8 (ASUS)
#
# Nutzung:
#   ./tools/local-llm/thermal_protect.sh status          # Live-Temperaturen, Lüfter, Governor, Boost (ohne sudo)
#   sudo ./tools/local-llm/thermal_protect.sh install    # Installiert dauerhaftes TLP-Profil + ASUS-Lüfter-Overboost
#   sudo ./tools/local-llm/thermal_protect.sh llm-mode   # Sofort aktivieren: ondemand, Boost AUS, 2,1 GHz, Lüfter aggressiv
#   sudo ./tools/local-llm/thermal_protect.sh turbo-mode # Zurück auf Boost AN (für kurze CPU-Kompilierläufe)

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
TLP_SRC="${SCRIPT_DIR}/thermal/10-contextra-thermal.conf"
TLP_DST="/etc/tlp.d/10-contextra-thermal.conf"

show_status() {
  echo "=== Contextra Hardware- & Thermik-Status ==="
  echo "CPU-Governor: $(cat /sys/devices/system/cpu/cpu0/cpufreq/scaling_governor 2>/dev/null || echo '?')"
  echo "CPU-Boost:    $(cat /sys/devices/system/cpu/cpufreq/boost 2>/dev/null || echo '?') (0=Aus/Kühl, 1=An/Heiß)"
  echo "CPU-Takt:     $(awk '{printf "%.0f MHz", $1/1000}' /sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq 2>/dev/null || echo '?') / Max $(awk '{printf "%.0f MHz", $1/1000}' /sys/devices/system/cpu/cpu0/cpufreq/scaling_max_freq 2>/dev/null || echo '?')"
  echo "Vega 8 DPM:   $(cat /sys/class/drm/card0/device/power_dpm_force_performance_level 2>/dev/null || echo '?')"
  echo ""
  sensors 2>/dev/null | grep -E '^(acpitz|k10temp|amdgpu|asus|cpu_fan|temp1|Tctl|edge|sclk)' || true
  echo ""
  echo "ACPI Trip Points:"
  acpi -t 2>/dev/null || true
  for t in /sys/class/thermal/thermal_zone0/trip_point_*_temp; do
    [ -f "$t" ] && echo "  $(basename "$t") = $(awk '{printf "%.1f °C", $1/1000}' "$t") ($(cat "${t%_temp}_type"))"
  done
  if command -v ryzenadj >/dev/null 2>&1; then
    echo "ryzenadj:     installiert ($(command -v ryzenadj))"
  else
    echo "ryzenadj:     nicht installiert (optional für 85 °C Hardware-SMU-Limit)"
  fi
}

apply_llm_mode() {
  if [ "$(id -u)" -ne 0 ]; then
    echo "Bitte mit sudo ausführen: sudo $0 $1" >&2
    exit 1
  fi
  echo ">>> Aktiviere kühlen LLM-/Benchmark-Modus (ondemand, Boost=0, Max 2,1 GHz)..."
  for gov in /sys/devices/system/cpu/cpu*/cpufreq/scaling_governor; do
    [ -w "$gov" ] && echo "ondemand" > "$gov"
  done
  [ -w /sys/devices/system/cpu/cpufreq/boost ] && echo 0 > /sys/devices/system/cpu/cpufreq/boost
  for mf in /sys/devices/system/cpu/cpu*/cpufreq/scaling_max_freq; do
    [ -w "$mf" ] && echo 2100000 > "$mf"
  done
  # ASUS Thermal Policy: 1 = Overboost (aggressivere Lüfterkurve gegen Hitzestau)
  if [ -w /sys/devices/platform/asus-nb-wmi/cpufv ]; then
    echo 1 > /sys/devices/platform/asus-nb-wmi/cpufv || true
    echo ">>> ASUS Lüfterprofil auf Overboost (cpufv=1) gestellt."
  fi
  # Falls ryzenadj installiert ist: hartes 85 °C Hardware-Temperaturlimit + 15W STAPM in der AMD-SMU setzen
  if command -v ryzenadj >/dev/null 2>&1; then
    ryzenadj --tctl-temp=85 --stapm-limit=15000 --fast-limit=18000 --slow-limit=15000 || true
    echo ">>> ryzenadj SMU-Limit gesetzt: Tctl<=85 °C, STAPM=15W."
  fi
  show_status
}

install_persistent() {
  if [ "$(id -u)" -ne 0 ]; then
    echo "Bitte mit sudo ausführen: sudo $0 install" >&2
    exit 1
  fi
  mkdir -p /etc/tlp.d
  cp "${TLP_SRC}" "${TLP_DST}"
  echo ">>> TLP-Konfiguration installiert: ${TLP_DST}"
  if command -v tlp >/dev/null 2>&1; then
    tlp start || true
  fi
  apply_llm_mode "install"
}

apply_turbo_mode() {
  if [ "$(id -u)" -ne 0 ]; then
    echo "Bitte mit sudo ausführen: sudo $0 turbo-mode" >&2
    exit 1
  fi
  [ -w /sys/devices/system/cpu/cpufreq/boost ] && echo 1 > /sys/devices/system/cpu/cpufreq/boost
  for gov in /sys/devices/system/cpu/cpu*/cpufreq/scaling_governor; do
    [ -w "$gov" ] && echo "ondemand" > "$gov"
  done
  if [ -w /sys/devices/platform/asus-nb-wmi/cpufv ]; then
    echo 0 > /sys/devices/platform/asus-nb-wmi/cpufv || true
  fi
  show_status
}

case "${1:-status}" in
  status) show_status ;;
  install) install_persistent ;;
  llm-mode) apply_llm_mode "llm-mode" ;;
  turbo-mode) apply_turbo_mode ;;
  *)
    echo "Verwendung: $0 {status|install|llm-mode|turbo-mode}" >&2
    exit 1
    ;;
esac
