#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define NUM_COLORS 6
#define MAX_PROGRAM_LEN 100000

/*
 * Part 2: Fulminating Farmland
 *
 * The robot starts at a red waypoint. The waypoints repeat in a pattern of 6:
 *   r(0) o(1) y(2) g(3) b(4) v(5)
 *
 * Given a multiset of color instructions, rearrange them so that each
 * instruction causes the robot to travel the maximum possible distance.
 *
 * Greedy strategy: at each step, pick the instruction that yields the
 * largest distance from the current position. If there is a tie, prefer
 * the instruction matching the current color (since same-color always
 * gives distance 6, which is >= any other distance from that position).
 */

typedef struct {
    int counts[NUM_COLORS];   /* remaining instructions per color */
    int total;                 /* total instructions remaining */
} Program;

static void program_init(Program *p, const char *program) {
    memset(p->counts, 0, sizeof(p->counts));
    p->total = 0;

    for (const char *c = program; *c != '\0'; c++) {
        switch (*c) {
            case 'r': p->counts[0]++; break;
            case 'o': p->counts[1]++; break;
            case 'y': p->counts[2]++; break;
            case 'g': p->counts[3]++; break;
            case 'b': p->counts[4]++; break;
            case 'v': p->counts[5]++; break;
            default:
                fprintf(stderr, "Error: invalid color character '%c'\n", *c);
                exit(EXIT_FAILURE);
        }
        p->total++;
    }
}

/*
 * Distance from `current` to the next waypoint of color `target`.
 * If current == target, distance is NUM_COLORS (full cycle).
 * Otherwise, distance is the forward modular distance.
 */
static int distance(int current, int target) {
    if (current == target) {
        return NUM_COLORS;
    }
    return ((target - current) + NUM_COLORS) % NUM_COLORS;
}

/*
 * Find the best instruction to use next: the color that causes the robot
 * to travel the furthest from the current position. If there are ties,
 * prefer the color with more remaining instructions.
 *
 * Returns the color index, or -1 if no instructions remain.
 */
static int pick_best(const Program *p, int current) {
    int best = -1;
    int best_dist = 0;
    int best_count = 0;

    for (int i = 0; i < NUM_COLORS; i++) {
        if (p->counts[i] <= 0) continue;

        int dist = distance(current, i);

        /* Pick the color with maximum distance */
        if (dist > best_dist) {
            best = i;
            best_dist = dist;
            best_count = p->counts[i];
        } else if (dist == best_dist) {
            /* Tie on distance: prefer the one with more remaining */
            if (p->counts[i] > best_count) {
                best = i;
                best_count = p->counts[i];
            }
        }
    }

    return best;
}

static long long solve(const Program *prog) {
    Program p = *prog;  /* work with a copy */
    long long total_distance = 0;
    int current = 0;  /* start at red */

    while (p.total > 0) {
        int best = pick_best(&p, current);
        if (best < 0) {
            fprintf(stderr, "Error: inconsistent state\n");
            exit(EXIT_FAILURE);
        }

        int dist = distance(current, best);
        total_distance += dist;
        p.counts[best]--;
        p.total--;
        current = best;
    }

    return total_distance;
}

static void print_usage(const char *prog_name) {
    fprintf(stderr, "Usage: %s <program_file>\n", prog_name);
    fprintf(stderr, "  Solves Day 2 Part 2: Fulminating Farmland\n");
}

int main(int argc, char *argv[]) {
    if (argc != 2) {
        print_usage(argv[0]);
        return EXIT_FAILURE;
    }

    FILE *file = fopen(argv[1], "r");
    if (!file) {
        fprintf(stderr, "Error: cannot open file '%s'\n", argv[1]);
        return EXIT_FAILURE;
    }

    char program[MAX_PROGRAM_LEN];
    if (fgets(program, sizeof(program), file) == NULL) {
        fprintf(stderr, "Error: cannot read from file '%s'\n", argv[1]);
        fclose(file);
        return EXIT_FAILURE;
    }

    /* Check for excessively long line (potential buffer issue) */
    size_t len = strlen(program);
    if (len >= MAX_PROGRAM_LEN - 1) {
        fprintf(stderr, "Error: program too long (max %d characters)\n",
                MAX_PROGRAM_LEN - 2);
        fclose(file);
        return EXIT_FAILURE;
    }

    fclose(file);

    /* Strip trailing newline/carriage return */
    program[strcspn(program, "\r\n")] = '\0';

    Program prog;
    program_init(&prog, program);

    long long result = solve(&prog);
    printf("%lld\n", result);

    return EXIT_SUCCESS;
}