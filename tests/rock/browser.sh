#!/bin/bash
# Runs a command that opens a browser, holding one of three slots shared by every agent on this machine.
D=$(dirname "$0"); while :; do for i in 1 2 3; do exec 9>"$D/slot$i.lock"; if flock -n 9; then "$@"; exit $?; fi; done; sleep 2; done
