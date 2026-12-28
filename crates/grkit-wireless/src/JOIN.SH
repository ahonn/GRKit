#!/bin/sh
# Leave the access point of the camera and join the network of the person, until the
# standard input ends. Then bring the access point back. The program
# (src/network.rs) puts this script, WPASUP and wpa.conf in the folder
# $1 in RAM, and holds the input: the access point also comes back when the
# program ends. Prints "joined", or "failed: " with a reason.
# With $2, the network is the ad-hoc cell of AirDrop: it gives no address, and
# the program makes its own interface (src/airdrop/tunnel.rs). GR IV has no
# ad-hoc mode: a hidden access point and a monitor interface take its place
# (src/airdrop/radio/nxp.rs).
T=$1
cell=$2
I=wlan0
nxp=
# GR IV has an interface for each use.
[ -d /sys/class/net/uap0 ] && { nxp=1; I=mlan0; }
[ -n "$nxp" ] && [ -n "$cell" ] && I=uap0
B=/sys/module/bcmdhd/parameters
M=/home/root/murata-driver
# The end of the tunnel.
R=10.77.0.2
log() { read -r u r </proc/uptime; echo "$u $*"; }
cd /
ap=0
sup=
stop=0
# A line for a program that ended must not end the script.
trap '' PIPE
restore() {
    trap '' TERM INT HUP
    trap - EXIT
    kill $dog 2>/dev/null
    if [ -n "$sup" ]; then
        kill $sup 2>/dev/null
        n=0
        while kill -0 $sup 2>/dev/null && [ $n -lt 30 ]; do usleep 100000; n=$((n + 1)); done
        kill -9 $sup 2>/dev/null
        wait $sup 2>/dev/null
    fi
    [ -n "$nxp" ] && [ -n "$cell" ] && iw dev grkitmon del 2>/dev/null
    ifconfig $I down 2>/dev/null
    [ -n "$cell" ] && route del -host $R dev lo 2>/dev/null
    # The person can turn the wireless LAN off in the meantime.
    wlan_off && ap=0
    if [ $ap = 1 ]; then
        n=0
        while [ $n -lt 3 ]; do
            start_wlan.sh ap >/dev/null 2>&1
            started=$?
            [ -n "$nxp" ] || started="$started, beacon time `wl bi 2>&1`"
            log "access point start: $started"
            hostapd_cli status >/dev/null 2>&1 && break
            stop_wlan.sh ap >/dev/null 2>&1
            n=$((n + 1))
        done
    fi
    # The folder of GR IV is a file system.
    [ -n "$nxp" ] && umount -l $T 2>/dev/null
    rm -rf $T
    exit
}
wlan_off() { [ "`cat /tmp/wlan_mode 2>/dev/null`" = off ]; }
# A setting of the chip: the log tells which ones it refused.
refused=
chip() { wl "$@" >/dev/null 2>&1 || refused="$refused $1"; }
fail() { echo "failed: $*"; exit 1; }
# Between the steps: the service ended, or the person turned the LAN off.
check() {
    [ $stop = 1 ] && fail "stopped"
    kill -0 $PPID 2>/dev/null || fail "service ended"
    wlan_off && fail "wireless LAN off"
}
trap restore EXIT
# Only a mark: an exit here could cut the start of restore.
trap 'stop=1' TERM INT HUP
me=$$
( sleep 90; kill $me ) </dev/null >/dev/null 2>&1 &
dog=$!
check
# From here the access point must come back, also if its status is unclear.
ap=1
if hostapd_cli status >/dev/null 2>&1; then
    read -r old </var/run/hostapd.pid
    stop_wlan.sh ap >/dev/null 2>&1
    # stop_wlan.sh does not wait for the end of hostapd. An ended process
    # stays as a zombie until its parent collects it.
    n=0
    while [ $n -lt 60 ]; do
        case "`grep '^State' /proc/$old/status 2>/dev/null`" in '' | *Z*) break ;; esac
        n=$((n + 1))
        usleep 50000
    done
    log "access point stopped"
    sleep 1
fi
if [ -d $B ]; then
    echo $M/cyw43455_sta.bin >$B/firmware_path
    echo $M/bcm943455wlsagb_Type1MW_Common_MP_170921_US26.txt >$B/nvram_path
    echo -n $M/43455_ricoh.clm_blob >$B/clm_path
fi
# The first start of the chip after the access point fails on GR III.
n=0
until ifconfig $I up 2>/dev/null; do
    n=$((n + 1))
    [ $n -ge 4 ] && fail "interface"
    check
    ifconfig $I down 2>/dev/null
    sleep 1
done
log "interface up after $n failures"
if [ -n "$cell" ] && [ -z "$nxp" ]; then
    # The chip has to listen all the time.
    wl mpc 0 >/dev/null 2>&1
    wl PM 0 >/dev/null 2>&1
    # Enable WMM/11n/aggregation/bursting if the firmware allows them in IBSS,
    # and cap hardware retries so frames left in the FIFO when the peer hops
    # off-channel do not stall the queue or drag the chip down to 1 Mbit/s.
    chip wme 1
    chip nmode 1
    chip ampdu 1
    chip frameburst 1
    chip rtsthresh 2347
    chip fragthresh 2346
    chip srl 2
    chip lrl 2
    # The driver can leave out the beacon time of wpa.conf.
    chip bi 10000
    log "chip refused:${refused:- nothing}"
    refused=
    # The chip tells of action frames with the events 59, 60, 75, and 79. The
    # text of the mask has its last byte first.
    set -- `wl event_msgs 2>/dev/null | sed -n 's/^0x\(..*\)\(..\)\(..\)\(..\)\(.\{14\}\)$/\1 \2 \3 \4 \5/p'`
    [ $# = 5 ] && wl event_msgs `printf '0x%s%02x%s%02x%s' $1 $((0x$2 | 0x88)) $3 $((0x$4 | 0x18)) $5` >/dev/null 2>&1
fi
if [ -n "$cell" ]; then
    ifconfig lo up
    route add -host $R dev lo 2>/dev/null
fi
if [ -n "$cell" ] && [ -n "$nxp" ]; then
    hostapd $T/wpa.conf </dev/null >$T/wpa.log 2>&1 &
    sup=$!
    n=0
    until hostapd_cli -p $T/hostapd -i $I status 2>/dev/null | grep -q '^state=ENABLED'; do
        [ $n -gt 2 ] && { kill -0 $sup 2>/dev/null || fail "hidden access point"; }
        [ $n -gt 40 ] && fail "cell not found"
        check
        n=$((n + 1))
        usleep 500000
    done
    # The monitor takes the channel of the access point.
    iw dev $I interface add grkitmon type monitor 2>/dev/null || fail "monitor"
    ifconfig grkitmon up 2>/dev/null || fail "monitor"
    log "hidden access point: `iw dev $I info 2>/dev/null | sed -n 's/^.*channel //p'`"
    kill $dog 2>/dev/null
    echo joined
    read -r end
    exit 0
fi
$T/WPASUP -i $I -D nl80211 -c $T/wpa.conf -f $T/wpa.log </dev/null >/dev/null 2>&1 &
sup=$!
n=0
until grep -q 'CTRL-EVENT-CONNECTED' $T/wpa.log 2>/dev/null; do
    grep -q 'reason=WRONG_KEY' $T/wpa.log 2>/dev/null && fail "wrong password"
    [ $n -gt 2 ] && { kill -0 $sup 2>/dev/null || fail "supplicant"; }
    [ $n -gt 40 ] && fail "${cell:-network} not found"
    check
    n=$((n + 1))
    usleep 500000
done
log "network joined"
if [ -n "$cell" ]; then
    # Re-apply runtime TX tuning in case joining the IBSS cell reset them.
    chip frameburst 1
    chip rtsthresh 2347
    chip srl 2
    chip lrl 2
    now=
    for name in wme nmode ampdu frameburst rtsthresh fragthresh srl lrl bi; do
        now="$now $name=`wl $name 2>&1`"
    done
    # Without quotes, so that it is one line.
    log chip refused in the cell:${refused:- nothing}, now:$now
fi
[ -n "$cell" ] || udhcpc -i $I -n -q -t 5 -T 2 -s $T/dhcp.sh </dev/null >/dev/null 2>&1 || fail "no address"
check
kill $dog 2>/dev/null
echo joined
read -r end
exit 0
