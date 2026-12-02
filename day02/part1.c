#include "common.h"
#include <errno.h>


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
