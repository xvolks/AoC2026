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

/// Tests for the tree square counter
func runTests() -> Bool {
    var runner = TestRunner()
    
    runner.test("Single square") {
        let content = """
        #...#
        .....
        .....
        .....
        #...#
        """
        
        let grid = Grid(content: content)!
        let counter = SquareCounter(grid: grid)
        try XCTAssertEqual(counter.countSquares(), 1)
    }
    
    runner.test("Offset square") {
        let content = """
        .#..#
        .....
        .....
        .#..#
        .....
        """
        
        let grid = Grid(content: content)!
        let counter = SquareCounter(grid: grid)
        try XCTAssertEqual(counter.countSquares(), 1)
    }
    
    runner.test("Small filled square") {
        let content = """
        .....
        .....
        .##..
        .##..
        .....
        """
        
        let grid = Grid(content: content)!
        let counter = SquareCounter(grid: grid)
        try XCTAssertEqual(counter.countSquares(), 1)
    }
    
    runner.test("Complex square") {
        let content = """
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#
        """
        
        let grid = Grid(content: content)!
        let counter = SquareCounter(grid: grid)
        try XCTAssertEqual(counter.countSquares(), 1)
    }
    
    runner.test("Two squares 1") {
        let content = """
        #..#
        .##.
        .##.
        #..#
        """
        
        let grid = Grid(content: content)!
        let counter = SquareCounter(grid: grid)
        try XCTAssertEqual(counter.countSquares(), 2)
    }
    
    runner.test("Two squares 2") {
        let content = """
        #...#
        .....
        ..#.#
        .....
        #.#.#
        """
        
        let grid = Grid(content: content)!
        let counter = SquareCounter(grid: grid)
        try XCTAssertEqual(counter.countSquares(), 2)
    }
    
    runner.test("Large square") {
        let content = """
        #...#..
        .......
        ..#...#
        .......
        #...#..
        .......
        ..#...#
        """
        
        let grid = Grid(content: content)!
        let counter = SquareCounter(grid: grid)
        try XCTAssertEqual(counter.countSquares(), 2)
    }
    
    runner.test("Mixed square") {
        let content = """
        .##..
        .##.#
        .....
        #.##.
        ..##.
        """
        
        let grid = Grid(content: content)!
        let counter = SquareCounter(grid: grid)
        try XCTAssertEqual(counter.countSquares(), 2)
    }
    
    runner.test("Five squares") {
        let content = """
        #.#.#
        .....
        #.#.#
        .....
        #.#.#
        """
        
        let grid = Grid(content: content)!
        let counter = SquareCounter(grid: grid)
        try XCTAssertEqual(counter.countSquares(), 5)
    }
    
    runner.test("Thirty squares") {
        let content = """
        #####
        #####
        #####
        #####
        #####
        """
        
        let grid = Grid(content: content)!
        let counter = SquareCounter(grid: grid)
        try XCTAssertEqual(counter.countSquares(), 30)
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
        let counter = SquareCounter(grid: grid)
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
    
    runner.test("Optimized version matches original") {
        let content = """
        #.#.#
        .....
        #.#.#
        .....
        #.#.#
        """
        
        let grid = Grid(content: content)!
        let counter = SquareCounter(grid: grid)
        try XCTAssertEqual(counter.countSquares(), 5)
        try XCTAssertEqual(counter.countSquaresOptimized(), 5)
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