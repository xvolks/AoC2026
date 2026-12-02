#include "common.h"
#include <string.h>
#include <errno.h>


const static char waypoints[] = "roygbv";
const static char waypoints_r[] = "rvbgyo";

/**
 * Returns NUL if all waypoints have been consumed,
 * else returns first occurence available
*/
/* char is_empty(const char* buffer) { */
/*   for (const char* p = buffer; *p == 0; p++) { */
/*     if (strchr(waypoints, *p)) return *p; */
/*   } */
/*   return 0; */
/* } */

/**
 * Returns NUL if all waypoints have been consumed,
 * else returns farthest waypoint available.
*/
char consume_farthest_waypoint(char* buffer, char current_waypoint) {
  char* p = strchr(buffer, current_waypoint);
  if (p) {
    *p = 'X';
    return current_waypoint;
  }
  p = strchr(waypoints_r, current_waypoint);
  if (p) {
    // Consider next waypoint
    p++;
    if (*p) {
      return consume_farthest_waypoint(buffer, *p);
    } else {
      // That was the last waypoint
      return 0;
    }
  } else {
    printf("[FATAL] invalid waypoint detected %c (0x%02x)\n", current_waypoint, current_waypoint);
    exit(1);
  }
}

#define DEBUG
#undef DEBUG

int part2(const char* input_filename) {
  size_t len = 0;
  char*  buffer;
  char*  save_buffer;
  int status = read_file(input_filename ,&buffer, &len);
  if (status == STATUS_KO) {
    printf("Failed %s\n", strerror(errno));
    return status;
  }
  save_buffer = buffer;

  unsigned int dist = 0; // distance('r', *buffer);
  char         current_waypoint = 'r';
  char         waypoint = 0;
  while (0 != (waypoint = consume_farthest_waypoint(buffer, current_waypoint))) {
    unsigned int d = distance(current_waypoint, waypoint);
    dist += d;
    #ifdef DEBUG
    printf("[TRACE] distance from %c to %c is %u, total: %u\n", current_waypoint, waypoint, d, dist);
    #endif
    current_waypoint = waypoint;
  }

  printf("Distance: %u\n", dist);
  free(save_buffer);
  return STATUS_OK;
}
