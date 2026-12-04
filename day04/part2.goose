import std;
import os;


let SAMPLE = """
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
""";

let SAMPLE_RESULT: u32 = 16;
let TRACE = false;

fn trace(msg) {
   if TRACE {
      print("[TRACE]: ", msg)
   }
}

fn trace(msg, a) {
   if TRACE {
      print("[TRACE]: ", msg, a)
   }
}

fn trace(msg, a, b, c) {
   if TRACE {
      print("[TRACE]: ", msg, a, b, c)
   }
}


fn trim_question_mark_end(s: u8[:]) -> u8[:] {
    var e = s.len;
    while e > 0 && s[e - 1] == '?' { e -= 1; }
    return s[..e];
}
fn trim_question_mark_start(s: u8[:]) -> u8[:] {
   var i = 0;
   while i < s.len && s[i] == '?' { i += 1; }
   return s[i..];
}
fn trim_question_mark(s: u8[:]) -> u8[:] {
    return trim_question_mark_start(trim_question_mark_end(s));
}


/// The goal is to find the smallest pattern that can be repeated
/// any number of times that will produce the given barcode string
fn smallest_substring(barcode: u8[..]) -> u32 {
    let n = barcode.len as u32;
    // try group size 1 … n
    for group_sz in 1 .. (n) {
        trace("Testing group size: ", group_sz);
        // placeholder for the instruction sequence
        var t: u8[..] = [..group_sz];
        t.resize(group_sz, 0);

        var ok = true;
        for i in 0 .. barcode.len {
           let ch = barcode[i];
           if ch != '?' {
              let idx = i % group_sz;
              if t[idx] == 0 {
                 // slot is free, fill it.
                 t[idx] = ch;
              } else if t[idx] != ch {
                 // this letter spot is already taken by another letter
                 ok = false;
                 break;
              }
           }
        };
        if ok {
           // found it
           return group_sz;            // smallest group size found
        }
    }
    trace("Barcode with no group: ", barcode);
    return n;
}

fn chr(a: u8) -> u8[>..] {
   var s: u8[>..] = "";
   s.push(a);
   return s;
}

fn parse_input(s: u8[..]) -> u32 {
   var acc: u32 = 0;
   var super_barcode: u8[>..] = [];
   let barcodes = split(s, '\n');
   for barcode in barcodes {
       super_barcode.append(barcode);
   }
   let count = smallest_substring(super_barcode.copy());
   acc += count;
   return acc;
}

fn main() {
    trace("hello, goose");
    let result = parse_input(SAMPLE);
    print("Result: ", result);
    assert(result == SAMPLE_RESULT);

    var puzzle: u8[>..] = [];
    guard read_file("puzzle.txt", puzzle) else {
        print("cannot read file");
        exit(1);
    }
    let result = parse_input(puzzle.copy());
    print("Result: ", result);
}
