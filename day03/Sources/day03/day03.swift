// The Swift Programming Language
// https://docs.swift.org/swift-book
import Foundation

let TRACE: Bool = false

func todo(_ s: String) -> Never {
    print("TODO \(s)")
    exit(2)
}

func trace(_ s: String) {
    if TRACE {
        print("[TRACE] \(s)")
    }
}

struct Puzzle {
    let width: Int
    let height: Int
    let tiles: Array<Int>
    let max_size: Int

    static func parse(_ data: String) -> Puzzle {
        var width: Int = 0
        var height: Int = 0
        var tiles = Array<Int>()
        let lines = data.split(whereSeparator: \.isNewline)
        width = lines[0].count
        height = lines.count
        trace("w: \(width), h: \(height)")
        for line in lines {
            for c in line {
                let v: Int = c == "#" ? 1 : 0
                tiles.append(v)
            }
        }
        return Puzzle(width:width, height:height, tiles:tiles, max_size: width*height)
    }

    func search_square_at(_ pos: Int) -> UInt {
        var acc: UInt = 0
        // current line is
        let current_line  = pos / self.width;

        // pos: we are the left/top corner
        // x: is the x position of that corner on the same line
        let x = (pos % self.width)
        let start_of_line = pos - x
        // We search after this position on x axis for right/top corner
        for i in x+1 ..< self.width {
            if self.tiles[start_of_line + i] == 1 {
                // We found a right/top corner, now search the other two
                // As we are searching squares, we know that all sides are equals
                // We call them `delta` here.
                let delta = i - x
                trace("Delta: \(delta) at \(start_of_line / self.width), \(i)")
                if delta > (self.height - current_line) {
                    // No room for this square
                    trace("No room for this square")
                    continue
                }
                // Now check if this segment has both bottom corners
                let skip_delta_lines = self.width * delta
                let br = (start_of_line + i) + skip_delta_lines
                if br > max_size {
                    // We are outside the puzzle, skip it
                    trace("Outside")
                    continue
                }
                let bl = start_of_line + x + skip_delta_lines
                if self.tiles[bl] == 1 && self.tiles[br] == 1 {
                    acc += 1
                } else {
                    trace("Nothing at \(bl) or \(br)")
                }
            }
        }
        return acc
    }

    func search_squares() -> UInt {
        var acc: UInt = 0
        for (i, c) in self.tiles.enumerated() {
            if c == 1 {
                let num = self.search_square_at(i)
                acc += num
            }
        }

        return acc
    }

}

@main
struct day03 {
    static func load_puzzle(_ input: String) -> Puzzle {
        //reading
        do {
            let puzzle = try String(contentsOfFile: input, encoding: .utf8)
            // print(puzzle)
            return Puzzle.parse(puzzle)
        }
        catch {
            print("Error reading input file \(input): \(error.localizedDescription)")
            exit(1)
        }
    }

    static func part1(_ input: String) -> UInt {
        let puzzle = load_puzzle(input)
        return puzzle.search_squares()
    }

    static func main() {
        trace("Hello, world!")
        let args = CommandLine.arguments

        // Iterate over the arguments
        // 0th arg is the executable itself
        var i = 0
        for arg in args {
            if i == 0 {

            } else {
                let result = part1(arg);
                print("Result: \(result)");
            }
            i += 1
        }
    }


}
