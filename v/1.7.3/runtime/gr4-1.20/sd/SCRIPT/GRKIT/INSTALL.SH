read t _ </proc/uptime; echo "$t install-start" >>/media/storage1/GRKIT/BOOT.TXT
/media/storage1/SCRIPT/GRKIT/CORE.BIN --install
status=$?
read t _ </proc/uptime; echo "$t install $status" >>/media/storage1/GRKIT/BOOT.TXT
if [ ! -e /tmp/grkit-trim ]; then
  : >/tmp/grkit-trim
  n=$(grep -c '' /media/storage1/GRKIT/BOOT.TXT 2>/dev/null)
  [ "${n:-0}" -gt 400 ] && tail -n 300 /media/storage1/GRKIT/BOOT.TXT >/tmp/grkit-trim && cat /tmp/grkit-trim >/media/storage1/GRKIT/BOOT.TXT
fi
echo GR_MODULE_INSTALL_EXIT_$status
exit 0
