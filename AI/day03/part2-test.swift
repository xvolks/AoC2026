import Foundation

/// Simple test framework
struct TestRunner {
    var passed = 0
    var failed = 0
    
    mutating func test(_ name: String, _ block: () throws -> Void) {
        do {
            try block()
            passed += 1
            print("✓ \(name)")
        } catch {
            failed += 1
            print("✗ \(name): \(error)")
        }
    }
    
    func report() -> Bool {
        print("\nResults: \(passed) passed, \(failed) failed")
        return failed == 0
    }
}

struct TestError: Error {
    let message: String
    init(_ message: String) { self.message = message }
}

func XCTAssertEqual<T: Equatable>(_ a: T, _ b: T, _ message: String = "") throws {
    if a != b {
        throw TestError("Expected \(b), got \(a) \(message)")
    }
}

func XCTAssertNil<T>(_ value: T?, _ message: String = "") throws {
    if value != nil {
        throw TestError("Expected nil, got \(value!) \(message)")
    }
}

/// Tests for the rotated square counter
func runTests() -> Bool {
    var runner = TestRunner()
    
    runner.test("Single square (grid-aligned)") {
        let content = """
        #...#
        .....
        .....
        .....
        #...#
        """
        
        let grid = Grid(content: content)!
        let counter = RotatedSquareCounter(grid: grid)
        try XCTAssertEqual(counter.countSquares(), 1)
    }
    
    runner.test("Rotated square 1") {
        let content = """
        .#...
        ....#
        .....
        #....
        ...#.
        """
        
        let grid = Grid(content: content)!
        let counter = RotatedSquareCounter(grid: grid)
        try XCTAssertEqual(counter.countSquares(), 1)
    }
    
    runner.test("Rotated square 2") {
        let content = """
        ..#..
        .....
        #...#
        .....
        ..#..
        """
        
        let grid = Grid(content: content)!
        let counter = RotatedSquareCounter(grid: grid)
        try XCTAssertEqual(counter.countSquares(), 1)
    }
    
    runner.test("Rotated square 3") {
        let content = """
        ....#..
        .......
        #......
        .......
        ......#
        .......
        ..#....
        """
        
        let grid = Grid(content: content)!
        let counter = RotatedSquareCounter(grid: grid)
        try XCTAssertEqual(counter.countSquares(), 1)
    }
    
    runner.test("Six squares (four small, medium, large)") {
        let content = """
        #..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#
        """
        
        let grid = Grid(content: content)!
        let counter = RotatedSquareCounter(grid: grid)
        try XCTAssertEqual(counter.countSquares(), 6)
    }
    
    runner.test("Six squares (rotated pattern)") {
        let content = """
        ..#....
        ....#..
        .#....#
        ...#...
        #....#.
        ..#....
        ....#..
        """
        
        let grid = Grid(content: content)!
        let counter = RotatedSquareCounter(grid: grid)
        try XCTAssertEqual(counter.countSquares(), 6)
    }
    
    runner.test("Five squares (complex pattern)") {
        let content = """
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#
        """
        
        let grid = Grid(content: content)!
        let counter = RotatedSquareCounter(grid: grid)
        try XCTAssertEqual(counter.countSquares(), 5)
    }
    
    runner.test("196 squares (full grid)") {
        let content = """
        #######
        #######
        #######
        #######
        #######
        #######
        #######
        """
        
        let grid = Grid(content: content)!
        let counter = RotatedSquareCounter(grid: grid)
        try XCTAssertEqual(counter.countSquares(), 196)
    }
    
    runner.test("No squares") {
        let content = """
        .....
        .....
        .....
        .....
        .....
        """
        
        let grid = Grid(content: content)!
        let counter = RotatedSquareCounter(grid: grid)
        try XCTAssertEqual(counter.countSquares(), 0)
    }
    
    runner.test("Invalid grid - empty") {
        try XCTAssertNil(Grid(content: ""))
    }
    
    runner.test("Invalid grid - different line lengths") {
        try XCTAssertNil(Grid(content: "...\n...."))
    }
    
    runner.test("Invalid grid - invalid character") {
        try XCTAssertNil(Grid(content: "...\n.*."))
    }
    
    return runner.report()
}

/// Main entry point for tests
@main
struct TestMain {
    static func main() {
        if runTests() {
            exit(0)
        } else {
            exit(1)
        }
    }
}