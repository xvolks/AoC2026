#!/usr/bin/env bash

CMD="$(basename "$0")"

mvn 2> /dev/null

if [[ $? == 127 ]]; then
  echo "Maven is not in PATH"
  MVN="$(find /Applications/IntelliJ\ IDEA.app/Contents/ -name mvn)"
else
  MVN=mnv
fi

"$MVN" -f day08/pom.xml $CMD
