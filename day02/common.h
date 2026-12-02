#pragma once

#ifndef __COMMON_H__
#define __COMMON_H__

#include <stdio.h>
#include <stdlib.h>

#define STATUS_OK 0
#define STATUS_KO -1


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

#endif  // __COMMON_H__
