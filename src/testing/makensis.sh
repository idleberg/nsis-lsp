#!/bin/sh
# Stands in for makensis, so the tests need no NSIS. A script fails to compile
# when a file named after it, ending in `.stderr`, says what to print; any other
# script compiles. Checked in rather than written by the tests, because Linux
# refuses to run a file that another thread still holds open for writing.
for script; do :; done

[ -f "$script.stderr" ] || exit 0
cat "$script.stderr" >&2
exit 1
