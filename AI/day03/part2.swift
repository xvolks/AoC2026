import Foundation

/// Loads and validates input from a file
func loadPuzzle(path: String) throws -> String {
    let url = URL(fileURLWithPath: path)
    let content = try String(contentsOf: url, encoding: .utf8)
    
    // Basic validation
    guard !content.isEmpty else {
        throw NSError(domain: "PuzzleError", code: 1, 
                      userInfo: [NSLocalizedDescriptionKey: "Puzzle file is empty"])
    }
    
    return content.trimmingCharacters(in: .whitespacesAndNewlines)
}

/// Main entry point for part 2
@main
struct Part2Main {
    static func main() {
        let filePath = "puzzle.txt"
        
        do {
            let content = try loadPuzzle(path: filePath)
            
            guard let grid = Grid(content: content) else {
                fputs("Error: Invalid grid format\n", stderr)
                exit(1)
            }
            
            let counter = RotatedSquareCounter(grid: grid)
            let result = counter.countSquares()
            
            print(result)
        } catch {
            fputs("Error: \(error.localizedDescription)\n", stderr)
            exit(1)
        }
    }
}