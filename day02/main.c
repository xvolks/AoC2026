#include <stdio.h>
#include <stdlib.h>

int part1(const char* input_filename);
int part2(const char* input_filename);

int main(int argc, char** argv) {
  if (argc < 2) {
    printf("Bye, World!\n");
    exit(1);
  }
  // printf("Hello, World!\n");
  return part1(argv[1]);
}
