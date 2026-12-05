import java.io.*;
import java.util.*;

interface Solver {
    long simulateKey(long previous, String key);
}

class Permutations {
    /**
     * This switches to BFS since the bruteforce approach is no longuer possible
     */
    public static Set<Long> reachable(List<String> presses, int maxLen, Solver solver) {
        Set<Long> visited = new HashSet<>(List.of(0L));
        List<Long> frontier = List.of(0L);
        for (int depth = 0; depth < maxLen && !frontier.isEmpty(); depth++) {
            List<Long> next = new ArrayList<>();
            for (long v : frontier) {
                for (String p : presses) {
                    long nv = solver.simulateKey(v, p);
                    if (visited.add(nv)) next.add(nv);
                }
            }
            frontier = next;
        }
        return visited;
    }
}



public class part2 {
    // public static boolean TRACE = false;
    public static boolean TRACE = true;

    static void trace(final String message) {
        if (TRACE) {
            System.out.println("[TRACE] " + message);
        }
    }

    static String removeBrackets(String original) {
        if (original.charAt(0) == '[' &&
            original.charAt(original.length() - 1) == ']') {
            return original.substring(1, original.length() - 1);
        }
        throw new RuntimeException(original + " should be [...]");
    }

    String loadInput(final String inputFilename) {
        try ( BufferedReader inp = new BufferedReader(new FileReader(inputFilename))) {
            String puzzle = inp.readLine();
            return puzzle;
        } catch (Exception e) {
            e.printStackTrace();
            System.exit(1);
            return null;
        }

    }

    long addNumber(long value, long add) {
        if (value == 0) {
            value = add;
        } else {
            value = value * 10 + add;
        }
        return value;
    }

    long divNumber(long value, long div) {
        return value / div;
    }

    long mulNumber(long value, long mul) {
        return value * mul;
    }

    long changeDigit(long value, char original, char replacement) {
        String valueAsString = Long.toString(value);
        return Long.parseLong(valueAsString.replace(original, replacement));
    }

    long simulateKey(long value, final String press) {
        // Technically we could have 34->56, but not in my case
        // So charAt(1) is a bit optimistic
        if (press.length() == 4 && press.charAt(1) == '-') {
            return changeDigit(value, press.charAt(0), press.charAt(3));
        }
        char first = press.charAt(0);
        long val;
        if (first >= '0' && first <= '9') {
            val = addNumber(value, Long.parseLong(""+first));
        } else {
            switch (press.charAt(0)) {
            case '*': {
                val = mulNumber(value, Long.parseLong(press.substring(1)));
                break;
            }
            case '/': {
                val = divNumber(value, Long.parseLong(press.substring(1)));
                break;
            }
            case 'b': {
                val = value / 10;
                break;
            }
            case 'o': {
                val = Long.parseLong(Long.toString(value, 8));
                break;
            }
            default: throw new RuntimeException("Unexpected key: " + press);
            }
        }
        // Any key press that goes above 9999 is ignored
        return val <= 9999 ? val : value;
    }

    Set<Long> dfsPermutations(final String puzzle, Solver solver) {
        List<String> puzzleButtons = Arrays.asList(puzzle.split(" "))
            .stream()
            .map(part1::removeBrackets)
            .toList();
        return Permutations.reachable(puzzleButtons, 100, solver);
    }

    public static void main(String[] args) {
        trace("Hello, world!");
        final part2 solver = new part2();
        final String puzzle = solver.loadInput(args[0]);
        trace(puzzle);
        Solver sol = new Solver() {
                public long simulateKey(long previous, String key) {
                    return solver.simulateKey(previous, key);
                }
        };
        long start = System.currentTimeMillis();
        Set<Long> values = solver.dfsPermutations(puzzle, sol);
        trace("Found " +values.size()+ " unique solutions!");
        long end = System.currentTimeMillis();

        System.out.println("Result: " + values
                           .stream()
                           .mapToLong(Long::longValue)
                           .sum());

        trace("Took: " + (end-start) + " ms");

    }
}
