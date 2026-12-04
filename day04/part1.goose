import std;
import dictionary;
import os;
import regex;


let SAMPLE = """
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
""";

let SAMPLE_RESULT: u32 = 16;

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


fn regex_from_barcode(barcode: u8[..]) -> regex::Regex {
   var r: u8[>..] = [];
   format_replaced(r, barcode, "?", ".");
   return regex::compile(r);
}

/// The goal is to find the smallest pattern that can be repeated
/// any number of times that will produce the given barcode string
fn smallest_substring(barcode: u8[..]) -> u32 {
   var len: u32 = 0;

   // manage obvious cases

   // empty line needs nothing
   if barcode.len == 0 {
      return 0;
   }

   // we can ignore all heading or trailing ? since they
   // will just repeat other characters
   let barcode = trim_question_mark(barcode);
   // print("Barcode: ", barcode);

   // only one character (or 0 if it was only ? chars) is always 1
   if barcode.len <= 1 {
      return 1;
   }

   // only one unique character is always 1
   // like `rrrr`
   var counts = dictionary<u8, u32> {};
   for c in barcode {
       let value = counts.get(c);
       if value {
          value ++;
       } else {
          counts.insert(c, 1);
       }
   }
   if counts.count == 1 {
      return 1;
   }

   // r????r this is 1: 2 different characters but one is ?
   if counts.count == 2 && counts.contains('?') {
      return 1;
   }

   // a?b -> length 3
   if counts.count == 3 && barcode.len == 3 && counts.contains('?') {
      return 3;
   }

   // a??b -> length 2, can always be ab|ab
   if counts.count == 3 && barcode.len == 4 && barcode[1] == '?' && barcode[2] == '?' {
      return 2;
   }

   // a???b -> length 5, cannot repeat
   if counts.count == 3 && barcode.len == 5 && barcode[1] == '?' && barcode[2] == '?' && barcode[3] == '?' {
      return 5;
   }

   // we have a barcode with all different values
   if counts.count == barcode.len {
      if counts.get('?') {
         // special case
      } else {
        return barcode.len as u32;
      }
   }

   // End of obvious cases <-------------------------------

   // case 1 is rgbrgbrgbr
   //      The first letter must be r,  check if the next one is r?
   //      The second letter must be g, check if the next two are rg?
   //      The third letter must be b,  check if the next 3 are rgb?
   //         Yes! repeat until end of string.
   //         OK, the pattern is rgb -> length 3
   // case 2 is o??v???y
   //      The first letter must be o,  check if the next one is o?
   //          Maybe: it's ?
   //      The second letter maybe any letter, check next two?
   //          Maybe: they are ?v, so it could be ov|ov
   //        WARNING: In this case the ?? are replaced by ov.
   //                 This ends if the hypothesis is wrong.
   //          Check of next 2 are ov?
   //                Maybe: they are ??
   //          Check of next 2 are ov?
   //                No: they are ?y
   //      So the ov pattern is wrong or incomplete.
   //      The pattern broke at 8th char.
   //      The maximal pattern len is 8 (length of barcode).
   //    The 2 chars pattern did not work, can we do it in 3?
   //      Take the 3 first letters: o??,
   //           check if it matches the next 3?
   //          No, they are v??, the o and v mismatches.
   //    The 3 chars pattern did not work, can we do it in 4?
   //      Take the 4 first letters: o??v,
   //           check if it matches the next 4?
   //          No, they are ???y, the v and y mismatches.
   //    The 4 chars pattern did not work, can we do it in 5?
   //      Take the 5 first letters: o??v?,
   //           check if it matches the next 5?
   //          Maybe there are only 3 left: ??y
   //          So consider only the first 3 chars: o??
   //          Check if they match o?? vs ??y: YES!
   //    If not match stop searching at barcode.len - 1
   //       In this case the result is barcode.len.
   //
   // case 3 is bg?v
   //    The first letter must be b, check the next one is b?
   //          No.
   //    The 1 char pattern did not work, can we do it in 2?
   //      The second letter must be g, check next two?
   //          No. bg vs. ?v -> g and v mismatch
   //    The 2 chars pattern did not work, can we do it in 3?
   //      The 3rd letter maybe any thing, check next 3?
   //          No. bg? vs. v?? as v is the last one, just check
   //          b != v -> so no
   //    We are barcode.len - 1. So the answer is barcode.len.


   print("Barcode: ", barcode);
   var pos = 0;
   for group_sz in 1..barcode.len-1 {
       loop {
            if is_compatible(barcode, pos, group_sz) {
               pos += group_sz;
               if pos >= barcode.len {
                  return group_sz as u32;
               }
            } else {
               break;
            }
      }
   }

   return barcode.len as u32;
}

fn is_compatible(barcode: u8[:], pos: i64, group_sz: i64) -> bool {
   if pos + group_sz > barcode.len {
      // This is possibly wrong? To check
      return true;
   }
   var a = barcode[pos..pos+group_sz];
   var remaining = 2*group_sz;
   if pos+remaining > barcode.len {
      remaining = barcode.len - pos;
      print("remaining: ", remaining);
      if remaining - group_sz <= 0 {
         print("Not enough chars to test, so make it ok");
         return true;
      } else {
         a = barcode[pos..pos+(remaining-group_sz)];
      }
   }
   let b = barcode[pos+group_sz..pos+remaining];
   print(b, " -> substring: ", pos+group_sz, " .. ", pos+remaining);
   print("a: ", a, ", b: ", b, ", pos: ", pos, ", group_sz: ", group_sz);
   if a.check(b) {
      return true;
   }
   return false;
}

fn check(a: u8[:], b: u8[:]) -> bool {
   assert(a.len == b.len);
   for i in 0..a.len {
       let ca = a[i];
       let cb = b[i];
       if ca == '?' || cb == '?' {
          continue;
       }
       if ca != cb {
          return false;
       }
   }
   return true;
}

fn parse_input(s: u8[..]) -> u32 {
   var acc: u32 = 0;
   let barcodes = split(s, '\n');
   for barcode in barcodes {
       let count = smallest_substring(barcode);
       acc += count;
       print("Barcode: ", barcode, ", count: ", count);
   }
   return acc;
}

fn main() {
    print("hello, goose");
    let result = parse_input(SAMPLE);
    print("Result: ", result);
    // assert(result == SAMPLE_RESULT);

    var puzzle: u8[>..] = [];
    guard read_file("puzzle.txt", puzzle) else {
        print("cannot read file");
        exit(1);
    }
    let result = parse_input(puzzle.copy());
    print("Result: ", result);
}
