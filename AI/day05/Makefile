# Day 5: Rhythmic Factory - Part 1

JAVA_FILES := part1.java Part1Test.java
MAIN_CLASS := Part1
TEST_CLASS := Part1Test
JUNIT_JAR := lib/junit-platform-console-standalone-1.10.2.jar
OUT_DIR := out
JAVA_HOME_BIN ?= /opt/homebrew/opt/openjdk@25/libexec/openjdk.jdk/Contents/Home/bin

JAVAC := $(JAVA_HOME_BIN)/javac
JAVA := $(JAVA_HOME_BIN)/java

.PHONY: all build run test clean

all: build test

build: out/Part1.class

out/Part1.class: $(JAVA_FILES) $(JUNIT_JAR)
	$(JAVAC) --release 21 -cp "$(JUNIT_JAR)" -d $(OUT_DIR) $(JAVA_FILES)

run: build
	$(JAVA) -cp $(OUT_DIR) $(MAIN_CLASS) puzzle.txt

test: build
	$(JAVA) -jar "$(JUNIT_JAR)" execute -cp $(OUT_DIR) --select-class=$(TEST_CLASS) --details=summary

clean:
	rm -rf $(OUT_DIR)
