case "$1" in
serve)
  if [ ! -e /tmp/grkit-serve ] && [ -e ${0%/*}/SERVE.BIN ]; then
    : >/tmp/grkit-serve
    (n=0
    while :; do
      (cd / && exec ${0%/*}/SERVE.BIN) &
      echo $! >/tmp/grkit-serve
      wait $! && break
      n=$((n + 1))
      if [ $n -gt 1 ]; then ${0%/*}/SERVE.BIN --mark-stopped; break; fi
      sleep 1
      [ -e /tmp/grkit-serve ] || break
    done
    rm -f /tmp/grkit-serve) </dev/null >/dev/null 2>&1 &
  fi
  exit 0 ;;
stop)
  if [ -e /tmp/grkit-serve ] && read pid _ </tmp/grkit-serve && [ -e /proc/$pid ]; then
    grep -q -- --from-ram /proc/$pid/cmdline && kill -TERM "$pid"
  elif [ -e /tmp/grkit-serve ] && [ ! -s /tmp/grkit-serve ]; then
    :
  else
    rm -f /tmp/grkit-serve
    [ -e ${0%/*}/SERVE.BIN ] && ${0%/*}/SERVE.BIN --mark-stopped
  fi
  exit 0 ;;
esac
[ -d /media/storage1/GRKIT ] || mkdir -p /media/storage1/GRKIT
if [ ! -e /tmp/grkit-boot ]; then
  : >/tmp/grkit-boot
  read t _ </proc/uptime; echo "$t load" >>/media/storage1/GRKIT/BOOT.TXT
fi
read t _ </proc/uptime; echo "$t scan-start" >>/media/storage1/GRKIT/BOOT.TXT
for core in CORE2.BIN CORE3.BIN CORE4.BIN; do [ -e ${0%/*}/$core ]; done
${0%/*}/CORE1.BIN --scan
status=$?
read t _ </proc/uptime; echo "$t scan $status" >>/media/storage1/GRKIT/BOOT.TXT
echo GR_MODULE_SCAN_EXIT_$status
exit 0
