#!/bin/sh
set -eu
mkdir -p tmp
count_file=tmp/server-start-count
count=0
if [ -f "$count_file" ]; then count=$(cat "$count_file"); fi
count=$((count + 1))
printf '%s\n' "$count" > "$count_file"
printf '%s\n' "$$" > tmp/server.pid
trap 'printf stopped\\n >> tmp/server-events; exit 0' INT TERM
printf 'started:%s\n' "$count" >> tmp/server-events
while :; do sleep 1; done
