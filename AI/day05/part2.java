import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

/**
 * Day 5: Rhythmic Factory - Part 2
 *
 * Solves for the sum of every distinct number reachable on a fancy microwave
 * with any number of button presses, where the screen displays at most four
 * digits. Buttons that would cause the displayed value to exceed four digits
 * instead do nothing.
 *
 * Reuses the button model and parser from Part 1 (same package).
 */
final class Part2 {

    private Part2() {
    }

    /** Maximum number of digits the screen can display (safety feature). */
    static final int MAX_DIGITS = 4;

    /**
     * Computes the sum of every distinct number reachable with any number of
     * button presses, starting from a screen showing 0.
     *
     * <p>The search space is finite: there are at most 9999 + 1 distinct
     * displayed values, so BFS terminates after every value has been visited
     * once. A button whose result would exceed {@value #MAX_DIGITS} digits is
     * skipped (the screen keeps its old value and that value is already in
     * the visited set).</p>
     *
     * @param buttons the available buttons
     * @return the sum of all reachable numbers
     */
    static long sumReachable(List<Part1.Button> buttons) {
        Set<Long> reachable = new HashSet<>();
        ArrayDeque<Long> queue = new ArrayDeque<>();
        queue.add(0L);
        reachable.add(0L);
        while (!queue.isEmpty()) {
            long value = queue.poll();
            for (Part1.Button button : buttons) {
                long next = button.apply(value);
                if (digitCount(next) <= MAX_DIGITS && reachable.add(next)) {
                    queue.add(next);
                }
            }
        }
        long sum = 0;
        for (long value : reachable) {
            sum += value;
        }
        return sum;
    }

    /** Number of decimal digits in a non-negative value. */
    static int digitCount(long value) {
        if (value == 0) {
            return 1;
        }
        int count = 0;
        while (value > 0) {
            count++;
            value /= 10;
        }
        return count;
    }

    public static void main(String[] args) throws IOException {
        Path inputPath = Path.of(args.length > 0 ? args[0] : "puzzle.txt");
        String input = Files.readString(inputPath);
        List<Part1.Button> buttons = Part1.parseButtons(input);
        System.out.println(sumReachable(buttons));
    }
}
