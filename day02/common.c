#include "common.h"

int read_file(const char* filename, char**buffer, size_t* len) {
  *len = 0;
  *buffer = NULL;
  int status = STATUS_OK;
  FILE* file = fopen(filename, "r");
  if (file == NULL) return STATUS_KO;

  // Goto end of file
  status = fseek(file, 0L, SEEK_END);
  if (status) goto end;

  // Get file len
  ssize_t length = ftell(file);
  if (length <= 0) {
    status = STATUS_KO;
    goto end;
  }

  // Go back to file start for reading
  status = fseek(file, 0L, SEEK_SET);
  if (status) goto end;

  // Allocate memory for reading
  *buffer = malloc(length + 1);
  if (! buffer) {
    status = STATUS_KO;
    goto end;
  }

  // Populate out parameter len
  *len = length;

  // Read the file len x 1 byte
  size_t read = fread(*buffer, 1, *len, file);
  if (read != *len) {
    status = STATUS_KO;
  } else {
    // Add nul terminator
    *(*buffer + *len + 1) = 0;
    goto success;
  }

 end:
  free(*buffer);
 success:
  fclose(file);
  return status;
}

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
