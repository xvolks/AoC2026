#include "common.h"
#include <string.h>
#include <errno.h>

int part2(const char* input_filename) {
  size_t len = 0;
  char*  buffer;
  int status = read_file(input_filename ,&buffer, &len);
  if (status == STATUS_KO) {
    printf("Failed %s\n", strerror(errno));
    return status;
  }

  free(buffer);
  return STATUS_OK;
}
