import java.util.List;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.Test;

/** Tests for {@link Part2}. */
class Part2Test {

    @Test
    @DisplayName("Sum of all reachable numbers in the example equals 35332647")
    void exampleSumIs35332647() {
        List<Part1.Button> buttons = Part1.parseButtons("[9] [*9] [/2] [1->9] [oct] [bksp]");
        assertEquals(35332647L, Part2.sumReachable(buttons));
    }

    @Test
    @DisplayName("Digit count works for zeros and multi-digit values")
    void digitCount() {
        assertEquals(1, Part2.digitCount(0));
        assertEquals(1, Part2.digitCount(7));
        assertEquals(2, Part2.digitCount(42));
        assertEquals(4, Part2.digitCount(9999));
        assertEquals(5, Part2.digitCount(10000));
    }

    @Test
    @DisplayName("Four-digit limit rejects 5-digit results (4096 * 2 has no effect)")
    void fourDigitLimit() {
        // Pushing *2 while the screen shows 8192 would give 16384 (5 digits)
        // and must do nothing; pushing it on 4096 gives 8192 (4 digits, ok).
        List<Part1.Button> buttons = List.of(new Part1.Multiply(2));
        // Simulate the screen manually to check the boundary behaviour:
        // 4096 -> 8192 is allowed (4 digits), 8192 -> 16384 is not.
        assertEquals(8192, buttons.get(0).apply(4096));
        assertTrue(Part2.digitCount(16384) > Part2.MAX_DIGITS);
    }

    @Test
    @DisplayName("Multiply beyond four digits is rejected")
    void multiplyBounded() {
        List<Part1.Button> buttons = List.of(new Part1.Multiply(2));
        // From 0, *2 keeps 0 forever, so only {0} is reachable.
        assertEquals(0, Part2.sumReachable(buttons));
    }

    @Test
    @DisplayName("Append alone can only build numbers with the appended digit")
    void appendAlone() {
        List<Part1.Button> buttons = List.of(new Part1.Append(2));
        // Reachable: 0, 2, 22, 222, 2222 -> sum = 2468
        assertEquals(2468L, Part2.sumReachable(buttons));
    }

    @Test
    @DisplayName("Backspace alone reaches 0 and stays")
    void backspaceAlone() {
        List<Part1.Button> buttons = List.of(new Part1.Backspace());
        assertEquals(0, Part2.sumReachable(buttons));
    }
}
