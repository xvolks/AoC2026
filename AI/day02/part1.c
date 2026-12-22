#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define PATTERN_LEN 6
#define COLOR_R 0
#define COLOR_O 1
#define COLOR_Y 2
#define COLOR_G 3
#define COLOR_B 4
#define COLOR_V 5

int color_to_index(char c) {
    switch(c) {
        case 'r': return COLOR_R;
        case 'o': return COLOR_O;
        case 'y': return COLOR_Y;
        case 'g': return COLOR_G;
        case 'b': return COLOR_B;
        case 'v': return COLOR_V;
        default: return -1;
    }
}

int calculate_distance_to_next(int current_color, int target_color) {
    // Robot starts at red (index 0)
    // Pattern is: r(0) o(1) y(2) g(3) b(4) v(5) repeating
    // Distance to next waypoint of target color
    // If current == target, distance is 6 (one full cycle)
    // Otherwise, it's the forward distance in the pattern

    if (current_color == target_color) {
        return PATTERN_LEN;
    }

    int distance = (target_color - current_color + PATTERN_LEN) % PATTERN_LEN;
    return distance;
}

long long solve_program(const char* program) {
    long long total_distance = 0;
    int current_color = COLOR_R; // Start at red

    for (int i = 0; program[i] != '\0'; i++) {
        int target_color = color_to_index(program[i]);

        if (target_color == -1) {
            fprintf(stderr, "Invalid color character: %c\n", program[i]);
            return -1;
        }

        int distance = calculate_distance_to_next(current_color, target_color);
        total_distance += distance;
        current_color = target_color;
    }

    return total_distance;
}

int main(int argc, char* argv[]) {
    if (argc != 2) {
        fprintf(stderr, "Usage: %s <program_file>\n", argv[0]);
        return 1;
    }

    FILE* file = fopen(argv[1], "r");
    if (!file) {
        fprintf(stderr, "Error opening file: %s\n", argv[1]);
        return 1;
    }

    char program[10000];
    if (fgets(program, sizeof(program), file) == NULL) {
        fprintf(stderr, "Error reading from file\n");
        fclose(file);
        return 1;
    }

    fclose(file);

    // Remove newline if present
    program[strcspn(program, "\n")] = 0;

    long long result = solve_program(program);

    if (result == -1) {
        return 1;
    }

    printf("%lld\n", result);
    return 0;
}