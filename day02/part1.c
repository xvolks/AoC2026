#include "common.h"
#include <string.h>
#include <errno.h>

#define STEP() do { distance++; p_start++; } while (0)

// To calculate the distance, this is some kind of forward ring
// so we can construct a function that takes a start and end, and returns the distance
unsigned int distance(char start, char end) {
  // The robot waypoints are in this order
  // (2 loops to simulate the ring):
  static const char waypoints[] = "roygbvroygbv";
  char* p_start = strchr(waypoints, start);
  if (! p_start) {
    // Encounter an illegal character like space or new line
    return 0;
  }

  // Ensure end is valid char
  if (! strchr(waypoints, end)) return 0;

  unsigned int distance = 0;
  STEP();
  while (*p_start != end) {
    STEP();
  }
  return distance;

}

int part1(const char* input_filename) {
  size_t len = 0;
  char*  buffer;
  char*  save_buffer;
  int    status = read_file(input_filename ,&buffer, &len);
  if (status == STATUS_KO) {
    printf("Failed %s\n", strerror(errno));
    return status;
  }
  save_buffer = buffer;

  unsigned int dist = distance('r', *buffer);
  while (*buffer) {
    char start = *buffer;
    buffer++;
    unsigned int d = distance(start, *buffer);
    dist += d;
    #ifdef DEBUG
    printf("[TRACE] distance from %c to %c is %u, total: %u\n", start, *buffer, d, dist);
    #endif
  }

  printf("Distance: %u\n", dist);
  free(save_buffer);
  return STATUS_OK;
}

void parse_ints(char* buffer, size_t len) {
  // For very large files, this might be a problem (int vs. size_t).
  int bytes_read=0;
  while (bytes_read < len) {
    uint32_t d;
    int read;
    int fields = sscanf(buffer + bytes_read, "%u\n%n", &d, &read);
    bytes_read += read;
    if (1 != fields) {
      printf("Unexpected token at %d\n", bytes_read);
    }
    printf("%u\n", d);
  }
}
