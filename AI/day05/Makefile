# Day 5: Rhythmic Factory - Part 1

JAVA_FILES := part1.java part2.java Part1Test.java Part2Test.java
MAIN_CLASS := Part2
TEST_CLASSES := Part1Test Part2Test
JUNIT_JAR := lib/junit-platform-console-standalone-1.10.2.jar
OUT_DIR := out
JAVA_HOME_BIN ?= /opt/homebrew/opt/openjdk@25/libexec/openjdk.jdk/Contents/Home/bin

JAVAC := $(JAVA_HOME_BIN)/javac
JAVA := $(JAVA_HOME_BIN)/java

.PHONY: all build run run-part1 run-part2 test clean

all: build test

build: out/Part1.class out/Part2.class

out/Part1.class: $(JAVA_FILES) $(JUNIT_JAR)
	$(JAVAC) --release 21 -cp "$(JUNIT_JAR)" -d $(OUT_DIR) $(JAVA_FILES)

out/Part2.class: out/Part1.class

run-part1: out/Part1.class
	$(JAVA) -cp $(OUT_DIR) Part1 puzzle.txt

run-part2: out/Part2.class
	$(JAVA) -cp $(OUT_DIR) Part2 puzzle.txt

run: run-part1 run-part2

test: build
	$(JAVA) -jar "$(JUNIT_JAR)" execute -cp $(OUT_DIR) --select-class=Part1Test --select-class=Part2Test --details=summary

clean:
	rm -rf $(OUT_DIR)
