#!/bin/sh
# Low-RAM launcher wrapper for Nokia 2.1 (Snapdragon 425 / Adreno 308 / 1 GB LPDDR3)
export GDK_BACKEND="${GDK_BACKEND:-wayland}"
# Prefer lightweight GLES renderer on Adreno 308; override with GSK_RENDERER=cairo if needed.
export GSK_RENDERER="${GSK_RENDERER:-gl}"
export MALLOC_ARENA_MAX=2
exec /usr/libexec/rf-phosh "$@"
