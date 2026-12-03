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

    /// For part2, the trick we did with grid aligned corners is pointless now.
    /// The first idea that comes to me is to measure distance between each point
    /// and sort those distances, for each distance that have at least 4 points,
    /// we may have a candidate square.
    /// As we will only compare distances from the same euclidian space, we can just
    /// store and compare the square of the distances (avoid a square root for each
    /// one of them).
    func search_rotated_squares() -> UInt {
        var acc: UInt = 0
        // distances dict is somthing like this
        //  distance | [list of points pair]
        // ----------+-----------------------
        //    12     | [(1,4), (8,13), (35, 4)]
        //    123    | [(5, 502), .... ]
        var distances = Dictionary<UInt, Array<(Int, Int)>>()
        for i in 0 ..< max_size {
            if tiles[i] == 1 {
                for j in (i+1) ..< max_size {
                    if tiles[j] == 1 {
                        distances[distance(i, j), default: []].append((i, j))
                    }
                }
            }
        }
        trace("Contains \(distances.count) distances")
        if distances.count < 50 {
            trace("\(distances)")
        }
        for distance in distances.keys {
            let points = distances[distance]
            if points!.count >= 4 {
                trace("Distance: \(distance)")
                acc += count_squares(distance, points!)
            }
        }
        return acc
    }

    func count_squares(_ dist: UInt, _ points: Array<(Int, Int)>) -> UInt {
        trace("Found \(points.count) points at the same distance")
        var prev: Int? = nil
        var found_rects = Set<Set<Int>>()
        for i in 0 ..< points.count {
            let pair0 = points[i]
            for j in (i+1) ..< points.count {
                let pair1 = points[j]
                let a = pair0.0
                let b = pair0.1
                let c = pair1.0
                let d = pair1.1
                let ac = distance(a, c)
                let bd = distance(b, d)
                let bc = distance(b, c)
                let ad = distance(a, d)
                if (ac == dist && bd == dist) {
                    let rect: Set<Int> = [a, b, c, d]
                    if rect.count == 4 {
                        // Here we have a lozenge
                        // To make it a rectangle, the diagonals must have the same length
                        // As we know that the 4 vertices have the same length in this case
                        // we are mostly sure to have a square.
                        if ad == bc {
                            found_rects.insert(rect)
                        }
                    }
                } else if (bc == dist && ad == dist) {
                    let rect: Set<Int> = [a, b, c, d]
                    if rect.count == 4 {
                        // Same case as if ac == bd == dist but for alternate corners order
                        if ac == bd {
                            found_rects.insert(rect)
                        }
                    }
                }
            }
        }
        trace("Found \(found_rects.count) rects: \(found_rects)")
        if found_rects.count < 50 {
            for r in found_rects {
                print_rect_coord(r)
            }
        }
        return UInt(found_rects.count)
    }

    func index_to_xy(_ idx: Int) -> (Int, Int) {
        let x = (idx % self.width)
        let y = (idx / self.width)
        return (x, y)
    }

    func print_rect_coord(_ rect: Set<Int>) {
        var s: String = ""
        for i in rect {
            let coord = index_to_xy(i)
            s += "\(coord), "
        }
        trace(s)
        dump_rect(rect)
    }

    func dump_rect(_ rect: Set<Int>) {
        if !TRACE {
            return
        }
        var temp_tiles = self.tiles
        for i in rect {
            assert(temp_tiles[i] == 1)
            temp_tiles[i] = 2
        }
        dump_tiles(temp_tiles)
    }

    func dump_tiles(_ l_tiles: Array<Int>?) {
        let t = l_tiles ?? self.tiles

        var s = ""
        for (i, c) in t.enumerated() {
            s += { switch c {
                   case 0: "."
                   case 1: "#"
                   case 2: "X"
                   default: "o"
                   }
            }()
            if i != 0 && i % self.width == (self.width-1) {
                print(s)
                s = ""
            }
        }
        print(s)
    }

    func distance(_ a: Int, _ b: Int) -> UInt  {
        let (x1, y1) = index_to_xy(a)
        let (x2, y2) = index_to_xy(b)

        let w = max(x1, x2) - min(x1, x2)
        let h = max(y1, y2) - min(y1, y2)

        return UInt(w*w) + UInt(h*h)
    }
}

@main
struct day03 {
    static func load_puzzle(_ input: String) -> Puzzle {
        //reading
        do {
            let puzzle = try String(contentsOfFile: input, encoding: .utf8)
            trace(puzzle)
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


    /// 8077 is too high -> I was counting diamonds
    static func part2(_ input: String) -> UInt {
        let puzzle = load_puzzle(input)
        return puzzle.search_rotated_squares()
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
                var result = part1(arg);
                print("Part 1: \(result)");
                result = part2(arg);
                print("Part 2: \(result)");
                exit(0)
            }
            i += 1
        }
    }


}
