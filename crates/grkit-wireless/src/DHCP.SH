#!/bin/sh
case "$1" in
deconfig) ifconfig $interface 0.0.0.0 ;;
bound | renew)
    ifconfig $interface $ip netmask ${subnet:-255.255.255.0}
    for r in $router; do route add default gw $r dev $interface; break; done
    ;;
esac
