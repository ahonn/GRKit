read t _ </proc/uptime; echo "$t install-start" >>/media/storage1/GRKIT/BOOT.TXT
k=/media/storage1/GRKIT/CORE.TXT
last=; [ -e $k ] && read last _ <$k
status=48; used=
case " CORE1.BIN CORE2.BIN CORE3.BIN CORE4.BIN " in *" $last "*) /media/storage1/SCRIPT/GRKIT/$last --known; status=$?; used=$last ;; esac
if [ $status = 48 ]; then
  for core in CORE1.BIN CORE2.BIN CORE3.BIN CORE4.BIN; do
    [ "$core" = "$last" ] && continue
    /media/storage1/SCRIPT/GRKIT/$core --known
    status=$?; used=$core
    case $status in 48) ;; *) break ;; esac
  done
fi
[ $status = 0 ] && [ "$used" != "$last" ] && echo $used >$k
case $status in 48)
  for core in CORE1.BIN CORE2.BIN CORE3.BIN; do
    /media/storage1/SCRIPT/GRKIT/$core --try
    status=$?
    case $status in 47) ;; *) break ;; esac
  done
  case $status in 47) /media/storage1/SCRIPT/GRKIT/CORE4.BIN --install; status=$? ;; esac
  ;;
esac
read t _ </proc/uptime; echo "$t install $status" >>/media/storage1/GRKIT/BOOT.TXT
if [ ! -e /tmp/grkit-trim ]; then
  : >/tmp/grkit-trim
  n=$(grep -c '' /media/storage1/GRKIT/BOOT.TXT 2>/dev/null)
  [ "${n:-0}" -gt 400 ] && tail -n 300 /media/storage1/GRKIT/BOOT.TXT >/tmp/grkit-trim && cat /tmp/grkit-trim >/media/storage1/GRKIT/BOOT.TXT
fi
echo GR_MODULE_INSTALL_EXIT_$status
exit 0
