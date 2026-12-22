CC = gcc
CFLAGS = -Wall -Wextra -std=c11
TARGET = part1

all: $(TARGET)

$(TARGET): part1.c
	$(CC) $(CFLAGS) -o $(TARGET) part1.c

test: $(TARGET)
	@echo "Running tests..."
	@./test_part1.sh

clean:
	rm -f $(TARGET)
	rm -f *.o

.PHONY: all test clean