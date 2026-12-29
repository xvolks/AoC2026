import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

/**
 * Day 5: Rhythmic Factory - Part 1
 *
 * Solves for the sum of every number reachable on a fancy microwave
 * in at most three button presses, starting from a screen showing 0.
 */
final class Part1 {

    private Part1() {
    }

    /** A fancy microwave button. */
    sealed interface Button permits Append, Multiply, Divide, Replace, Octal, Backspace {
        /** Applies this button to the displayed value. */
        long apply(long value);
    }

    /** {@code [A]}: appends A to the displayed value. */
    record Append(long digit) implements Button {
        @Override
        public long apply(long value) {
            if (value == 0) {
                return digit;
            }
            return value * 10 + digit;
        }
    }

    /** {@code [*A]}: multiplies the displayed value by A. */
    record Multiply(long factor) implements Button {
        @Override
        public long apply(long value) {
            return value * factor;
        }
    }

    /** {@code [/A]}: divides the displayed value by A, rounded down. */
    record Divide(long divisor) implements Button {
        @Override
        public long apply(long value) {
            return value / divisor;
        }
    }

    /** {@code [A->B]}: replaces all instances of A with B. */
    record Replace(int from, int to) implements Button {
        @Override
        public long apply(long value) {
            if (value == 0) {
                // "If the displayed value is 0, pushing [0->8] would change the value to 8."
                return from == 0 ? to : 0;
            }
            StringBuilder sb = new StringBuilder(Long.toString(value));
            for (int i = 0; i < sb.length(); i++) {
                if (sb.charAt(i) - '0' == from) {
                    sb.setCharAt(i, (char) ('0' + to));
                }
            }
            return Long.parseLong(sb.toString());
        }
    }

    /** {@code [oct]}: replaces the displayed value with the digits of its octal representation. */
    record Octal() implements Button {
        @Override
        public long apply(long value) {
            return Long.parseLong(Long.toOctalString(value));
        }
    }

    /** {@code [bksp]}: removes the rightmost digit of the displayed value. */
    record Backspace() implements Button {
        @Override
        public long apply(long value) {
            if (value == 0) {
                return 0;
            }
            return value / 10;
        }
    }

    /**
     * Parses a single button such as {@code [9]}, {@code [*11]}, {@code [/7]},
     * {@code [1->9]}, {@code [oct]} or {@code [bksp]}.
     *
     * @param token the token including surrounding brackets
     * @return the parsed button
     * @throws IllegalArgumentException if the token is malformed
     */
    static Button parseButton(String token) {
        if (token.length() < 3 || token.charAt(0) != '[' || token.charAt(token.length() - 1) != ']') {
            throw new IllegalArgumentException("Malformed button token: " + token);
        }
        String body = token.substring(1, token.length() - 1);
        if (body.equals("oct")) {
            return new Octal();
        }
        if (body.equals("bksp")) {
            return new Backspace();
        }
        if (body.startsWith("*")) {
            return new Multiply(parseNonNegative(body.substring(1), "factor"));
        }
        if (body.startsWith("/")) {
            return new Divide(parsePositive(body.substring(1), "divisor"));
        }
        int arrow = body.indexOf("->");
        if (arrow >= 0) {
            int from = parseDigit(body.substring(0, arrow));
            int to = parseDigit(body.substring(arrow + 2));
            return new Replace(from, to);
        }
        return new Append(parseDigit(body));
    }

    private static int parseDigit(String s) {
        if (s.length() != 1 || !Character.isDigit(s.charAt(0))) {
            throw new IllegalArgumentException("Expected a single digit but got: " + s);
        }
        return s.charAt(0) - '0';
    }

    private static long parsePositive(String s, String what) {
        long v = parseNonNegative(s, what);
        if (v <= 0) {
            throw new IllegalArgumentException("Expected a positive " + what + " but got: " + s);
        }
        return v;
    }

    private static long parseNonNegative(String s, String what) {
        if (s.isEmpty()) {
            throw new IllegalArgumentException("Expected a non-negative " + what + " but got an empty string");
        }
        for (int i = 0; i < s.length(); i++) {
            if (!Character.isDigit(s.charAt(i))) {
                throw new IllegalArgumentException("Expected a non-negative " + what + " but got: " + s);
            }
        }
        return Long.parseLong(s);
    }

    /** Parses the puzzle input line into buttons. */
    static List<Button> parseButtons(String input) {
        List<Button> buttons = new ArrayList<>();
        for (String token : input.trim().split("\\s+")) {
            if (!token.isEmpty()) {
                buttons.add(parseButton(token));
            }
        }
        return List.copyOf(buttons);
    }

    /**
     * Computes the sum of every distinct number reachable in at most
     * {@code maxPresses} button presses, starting from 0.
     *
     * @param buttons    the available buttons
     * @param maxPresses the maximum number of presses allowed
     * @return the sum of all reachable numbers
     */
    static long sumReachable(List<Button> buttons, int maxPresses) {
        Set<Long> reachable = new HashSet<>();
        ArrayDeque<State> queue = new ArrayDeque<>();
        queue.add(new State(0L, 0));
        reachable.add(0L);
        while (!queue.isEmpty()) {
            State state = queue.poll();
            if (state.presses == maxPresses) {
                continue;
            }
            for (Button button : buttons) {
                long next = button.apply(state.value);
                if (reachable.add(next)) {
                    queue.add(new State(next, state.presses + 1));
                }
            }
        }
        long sum = 0;
        for (long value : reachable) {
            sum += value;
        }
        return sum;
    }

    /** A BFS state: a displayed value together with the press count used to reach it. */
    private record State(long value, int presses) {
    }

    public static void main(String[] args) throws IOException {
        Path inputPath = Path.of(args.length > 0 ? args[0] : "puzzle.txt");
        String input = Files.readString(inputPath);
        List<Button> buttons = parseButtons(input);
        System.out.println(sumReachable(buttons, 3));
    }
}
