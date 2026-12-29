import java.util.List;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.Test;

/** Tests for {@link Part1}. */
class Part1Test {

    @Test
    @DisplayName("Sum of reachable numbers in the example equals 4268")
    void exampleSumIs4268() {
        List<Part1.Button> buttons = Part1.parseButtons("[9] [*9] [/2] [1->9] [oct] [bksp]");
        assertEquals(4268L, Part1.sumReachable(buttons, 3));
    }

    @Test
    @DisplayName("Append button replaces 0 with the digit, then appends")
    void append() {
        Part1.Button append = new Part1.Append(3);
        assertEquals(3, append.apply(0));
        assertEquals(33, append.apply(3));
        assertEquals(333, append.apply(33));
    }

    @Test
    @DisplayName("Multiply button keeps 0 at 0 and multiplies otherwise")
    void multiply() {
        Part1.Button mul = new Part1.Multiply(11);
        assertEquals(0, mul.apply(0));
        assertEquals(1353, mul.apply(123));
    }

    @Test
    @DisplayName("Divide button floors the division")
    void divide() {
        Part1.Button div = new Part1.Divide(7);
        assertEquals(16, div.apply(118));
        assertEquals(2, div.apply(16));
        assertEquals(0, div.apply(2));
    }

    @Test
    @DisplayName("Replace button replaces all instances of the digit")
    void replace() {
        Part1.Button rep = new Part1.Replace(1, 8);
        assertEquals(808, rep.apply(101));
        assertEquals(0, rep.apply(0));
    }

    @Test
    @DisplayName("Replace 0->8 on a zero screen gives 8")
    void replaceZero() {
        Part1.Button rep = new Part1.Replace(0, 8);
        assertEquals(8, rep.apply(0));
        assertEquals(18, rep.apply(10));
    }

    @Test
    @DisplayName("Octal button converts to the digits of the octal representation")
    void octal() {
        Part1.Button oct = new Part1.Octal();
        assertEquals(173, oct.apply(123));
        assertEquals(255, oct.apply(173));
    }

    @Test
    @DisplayName("Backspace removes the rightmost digit")
    void backspace() {
        Part1.Button bksp = new Part1.Backspace();
        assertEquals(2, bksp.apply(26));
        assertEquals(0, bksp.apply(2));
        assertEquals(0, bksp.apply(0));
    }

    @Test
    @DisplayName("Parses a full example button list")
    void parseButtons() {
        List<Part1.Button> buttons = Part1.parseButtons("[9] [*9] [/2] [1->9] [oct] [bksp]");
        assertEquals(6, buttons.size());
        assertEquals(new Part1.Append(9), buttons.get(0));
        assertEquals(new Part1.Multiply(9), buttons.get(1));
        assertEquals(new Part1.Divide(2), buttons.get(2));
        assertEquals(new Part1.Replace(1, 9), buttons.get(3));
        assertEquals(new Part1.Octal(), buttons.get(4));
        assertEquals(new Part1.Backspace(), buttons.get(5));
    }

    @Test
    @DisplayName("Rejects malformed button tokens")
    void rejectsMalformedButtons() {
        assertThrows(IllegalArgumentException.class, () -> Part1.parseButton("9"));
        assertThrows(IllegalArgumentException.class, () -> Part1.parseButton("[12]"));
        assertThrows(IllegalArgumentException.class, () -> Part1.parseButton("[/0]"));
        assertThrows(IllegalArgumentException.class, () -> Part1.parseButton("[*]"));
        assertThrows(IllegalArgumentException.class, () -> Part1.parseButton("[1->x]"));
    }

    @Test
    @DisplayName("Zero presses reaches only 0")
    void zeroPresses() {
        List<Part1.Button> buttons = Part1.parseButtons("[9] [*9] [/2] [1->9] [oct] [bksp]");
        assertEquals(0, Part1.sumReachable(buttons, 0));
    }
}
