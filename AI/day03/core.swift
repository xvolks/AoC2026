import Foundation

/// Represents a 2D grid of trees and ground
struct Grid {
    let rows: [[Character]]
    
    init?(content: String) {
        let lines = content.split(separator: "\n", omittingEmptySubsequences: true)
        guard !lines.isEmpty else { return nil }
        
        // Validate that all lines have the same length
        let width = lines[0].count
        guard lines.allSatisfy({ $0.count == width }) else { return nil }
        
        // Convert to Character grid
        var grid = [[Character]]()
        for line in lines {
            var row = [Character]()
            row.reserveCapacity(width)
            for ch in line {
                guard ch == "#" || ch == "." else { return nil }
                row.append(ch)
            }
            grid.append(row)
        }
        
        self.rows = grid
    }
    
    /// Check if a position contains a tree
    func hasTree(row: Int, col: Int) -> Bool {
        guard row >= 0 && row < rows.count,
              col >= 0 && col < rows[row].count else {
            return false
        }
        return rows[row][col] == "#"
    }
    
    var rowCount: Int { rows.count }
    var colCount: Int { rows.isEmpty ? 0 : rows[0].count }
}

/// Counts the number of grid-aligned squares with trees at all four corners
struct SquareCounter {
    let grid: Grid
    
    init(grid: Grid) {
        self.grid = grid
    }
    
    /// Count all valid squares in the grid
    /// A square is valid if all four corners contain trees
    func countSquares() -> Int {
        var count = 0
        
        // For efficiency, we can optimize by:
        // 1. Only checking pairs of trees in the same row as potential top corners
        // 2. For each pair, checking if there's a matching bottom pair at the same distance
        
        // Collect all tree positions
        var treePositions = [(row: Int, col: Int)]()
        for r in 0..<grid.rowCount {
            for c in 0..<grid.colCount {
                if grid.hasTree(row: r, col: c) {
                    treePositions.append((r, c))
                }
            }
        }
        
        // For each pair of trees in the same row (potential top corners)
        for i in 0..<treePositions.count {
            let p1 = treePositions[i]
            
            // Find all trees in the same row
            for j in (i+1)..<treePositions.count {
                let p2 = treePositions[j]
                
                // Same row?
                guard p1.row == p2.row else { continue }
                
                let leftCol = min(p1.col, p2.col)
                let rightCol = max(p1.col, p2.col)
                let width = rightCol - leftCol
                
                // Check if width > 0 (not a degenerate "square")
                guard width > 0 else { continue }
                
                // Calculate the row offset for the square
                let rowOffset = width
                
                // Check if bottom corners exist
                let bottomRow = p1.row + rowOffset
                if grid.hasTree(row: bottomRow, col: leftCol) &&
                   grid.hasTree(row: bottomRow, col: rightCol) {
                    count += 1
                }
            }
        }
        
        return count
    }
    
    /// Optimized version using a set for O(1) tree lookups
    func countSquaresOptimized() -> Int {
        // Build a set of tree positions for O(1) lookup
        var treeSet = Set<Int>()
        for r in 0..<grid.rowCount {
            for c in 0..<grid.colCount {
                if grid.hasTree(row: r, col: c) {
                    // Encode position as r * width + c for uniqueness
                    treeSet.insert(r * grid.colCount + c)
                }
            }
        }
        
        func hasTree(row: Int, col: Int) -> Bool {
            guard row >= 0 && row < grid.rowCount,
                  col >= 0 && col < grid.colCount else {
                return false
            }
            return treeSet.contains(row * grid.colCount + col)
        }
        
        var count = 0
        
        // Collect all tree positions
        var treePositions = [(row: Int, col: Int)]()
        for r in 0..<grid.rowCount {
            for c in 0..<grid.colCount {
                if hasTree(row: r, col: c) {
                    treePositions.append((r, c))
                }
            }
        }
        
        // For each pair of trees in the same row (potential top corners)
        for i in 0..<treePositions.count {
            let p1 = treePositions[i]
            
            for j in (i+1)..<treePositions.count {
                let p2 = treePositions[j]
                
                guard p1.row == p2.row else { continue }
                
                let leftCol = min(p1.col, p2.col)
                let rightCol = max(p1.col, p2.col)
                let width = rightCol - leftCol
                
                guard width > 0 else { continue }
                
                let rowOffset = width
                let bottomRow = p1.row + rowOffset
                
                if hasTree(row: bottomRow, col: leftCol) &&
                   hasTree(row: bottomRow, col: rightCol) {
                    count += 1
                }
            }
        }
        
        return count
    }
}