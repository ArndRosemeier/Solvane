#!/bin/bash
# after2.sh <output of an earlier task> <json>:<name>:<limit>…: starts when that task has truly ended (its last line says so)
until tail -n 1 "$1" | grep -q "^\[exited with\|^\[killed"; do sleep 5; done; shift
exec bash /c/Projekte/_runs/webfilm/chain.sh "$@"
