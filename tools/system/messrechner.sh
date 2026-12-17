#!/usr/bin/env bash
# Richtet den Entwicklungsrechner (Ryzen 5 3500U, 10 GB RAM) dauerhaft für stabile Messläufe ein.
# Aufruf: sudo tools/system/messrechner.sh install | status | remove
# Wirkung: Turbo aus (weniger Hitze, reproduzierbarere Takte), Governor performance bei 2,1 GHz,
# Speicher: zram als bevorzugter Swap (Priorität 100), page-cluster 0, Swapfile nur als Reserve.
set -euo pipefail
SYSCTL=/etc/sysctl.d/98-contextra-messen.conf
UNIT=/etc/systemd/system/contextra-messrechner.service
BOOST=/sys/devices/system/cpu/cpufreq/boost

status() {
  echo "boost:        $(cat "$BOOST" 2>/dev/null || echo n/a) (0 = Turbo aus)"
  echo "governor:     $(cat /sys/devices/system/cpu/cpu0/cpufreq/scaling_governor)"
  echo "max-takt:     $(cat /sys/devices/system/cpu/cpu0/cpufreq/scaling_max_freq) kHz"
  echo "swappiness:   $(cat /proc/sys/vm/swappiness)  page-cluster: $(cat /proc/sys/vm/page-cluster)"
  swapon --show
  sensors 2>/dev/null | grep -E 'Tctl|fan' || true
}

install_all() {
  [ "$(id -u)" = 0 ] || { echo "root nötig: sudo $0 install" >&2; exit 1; }
  cat > "$SYSCTL" <<'EOF'
# Contextra-Messrechner: zram zuerst, komprimiertes Auslagern ist billig, Seiten-Cluster 1 passt zu zram.
vm.swappiness = 100
vm.page-cluster = 0
vm.watermark_scale_factor = 125
vm.dirty_bytes = 20000000
vm.dirty_background_bytes = 5000000
EOF
  cat > "$UNIT" <<'EOF'
[Unit]
Description=Contextra-Messrechner: Turbo aus, Governor performance
After=multi-user.target

[Service]
Type=oneshot
RemainAfterExit=yes
ExecStart=/bin/sh -c 'echo 0 > /sys/devices/system/cpu/cpufreq/boost; for g in /sys/devices/system/cpu/cpu*/cpufreq/scaling_governor; do echo performance > "$g"; done'

[Install]
WantedBy=multi-user.target
EOF
  sysctl -q --system
  systemctl daemon-reload
  systemctl enable --now contextra-messrechner.service
  status
}

remove_all() {
  [ "$(id -u)" = 0 ] || { echo "root nötig" >&2; exit 1; }
  systemctl disable --now contextra-messrechner.service || true
  rm -f "$UNIT" "$SYSCTL"
  echo 1 > "$BOOST" || true
  systemctl daemon-reload
}

case "${1:-status}" in
  install) install_all ;;
  remove) remove_all ;;
  status) status ;;
  *) echo "Aufruf: $0 install|status|remove" >&2; exit 2 ;;
esac
