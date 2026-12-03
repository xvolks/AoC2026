#!/usr/bin/env bash

# rebuild program if necessary
if [[ $DEBUG != 1 ]]; then
  make release || exit 2
else
  make build || exit 2
fi

# where is this f*cking binary with Swift?
EXE='echo "Cannot find the executable day03"'
FLAVOR=Debug
if [[ $DEBUG != 1 ]]; then
  FLAVOR=Release
fi

for f in $(find .build -type f -name day03 | grep $FLAVOR); do
  if [[ $(file -b $f) == "Mach-O 64-bit executable arm64" ]]; then
    EXE=$f
    echo "Running $EXE"
  fi
done

# run program with some arguments
"$EXE" "$@"
