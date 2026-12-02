#pragma once

#ifndef __COMMON_H__
#define __COMMON_H__

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define STATUS_OK 0
#define STATUS_KO -1


int read_file(const char* filename, char**buffer, size_t* len);

#define STEP() do { distance++; p_start++; } while (0)

// To calculate the distance, this is some kind of forward ring
// so we can construct a function that takes a start and end, and returns the distance
unsigned int distance(char start, char end);

#endif  // __COMMON_H__
