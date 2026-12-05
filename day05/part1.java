import java.io.*;
import java.util.*;

class Permutations {

    public static List<List<String>> permutations(List<String> items, int maxLen) {
        List<List<String>> result = new ArrayList<>();
        backtrack(items, maxLen, new boolean[items.size()], new ArrayList<>(), result);
        return result;
    }

    private static void backtrack(List<String> items, int maxLen, boolean[] used,
                                  List<String> current, List<List<String>> result) {
        result.add(new ArrayList<>(current));   // includes the empty list first
        if (current.size() == maxLen) return;

        for (int i = 0; i < items.size(); i++) {
            // This line for generic non repeatable permutations
            // of the same item
            // if (used[i]) continue;
            used[i] = true;
            current.add(items.get(i));
            backtrack(items, maxLen, used, current, result);
            current.remove(current.size() - 1);
            used[i] = false;
        }
    }
}



public class part1 {
    public static boolean TRACE = false;
    // public static boolean TRACE = true;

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

    long computeCombinaison(final List<String> btnPresses) {
        long value = 0;
        for (String press : btnPresses) {
            // Technically we could have 34->56, but not in my case
            // So charAt(1) is a bit optimistic
            if (press.length() == 4 && press.charAt(1) == '-') {
                value = changeDigit(value, press.charAt(0), press.charAt(3));
                continue;
            }
            switch (press.charAt(0)) {
            case '9': {
                value = addNumber(value, 9);
                break;
            }
            case '8': {
                value = addNumber(value, 8);
                break;
            }
            case '2': {
                value = addNumber(value, 2);
                break;
            }
            case '*': {
                value = mulNumber(value, Long.parseLong(press.substring(1)));
                break;
            }
            case '/': {
                value = divNumber(value, Long.parseLong(press.substring(1)));
                break;
            }
            case 'b': {
                String s = Long.toString(value);
                s = s.substring(0, s.length() - 1);
                if (s.length() > 0) {
                    value = Long.parseLong(s);
                } else {
                    value = 0;
                }
                break;
            }
            case 'o': {
                value = Long.parseLong(Long.toString(value, 8));
                break;
            }
            }
        }
        return value;
    }

    List<List<String>> createAllCombinations(final String puzzle) {
        List<String> puzzleButtons = Arrays.asList(puzzle.split(" "))
            .stream()
            .map(part1::removeBrackets)
            .toList();
        var perm = Permutations.permutations(puzzleButtons, 3);
        return perm;
    }

    public static void main(String[] args) {
        trace("Hello, world!");
        long value = 123;
        value = Long.parseLong(Long.toString(value, 8));
        trace("oct: "+ value);
        final part1 solver = new part1();
        final String puzzle = solver.loadInput(args[0]);
        trace(puzzle);
        List<List<String>> combinations = solver.createAllCombinations(puzzle);
        trace("Found " +combinations.size()+ " combinations!");
        Set<Long> values = new HashSet<>();
        for (List<String> combination : combinations) {
            trace(combination.toString());
            long l = solver.computeCombinaison(combination);
            values.add(l);
        }
        trace(values.toString());
        System.out.println("Result: " + values
                           .stream()
                           .mapToLong(Long::longValue)
                           .sum());

    }
}
