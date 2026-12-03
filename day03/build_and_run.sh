#!/usr/bin/env bash

# rebuild program if necessary
make build || exit 2

# where is this f*cking binary with Swift?
EXE='echo "Cannot find the executable day03"'

for f in $(find .build -type f -name day03); do
  if [[ $(file -b $f) == "Mach-O 64-bit executable arm64" ]]; then
    EXE=$f
  fi
done

# run program with some arguments
"$EXE" "$@"
