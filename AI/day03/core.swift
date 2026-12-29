import Foundation

/// Represents a 2D position that can be used in Sets
struct Position: Hashable {
    let row: Int
    let col: Int
    
    init(_ row: Int, _ col: Int) {
        self.row = row
        self.col = col
    }
}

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
    
    /// Build a set of tree positions for O(1) lookup
    func buildTreeSet() -> Set<Int> {
        var treeSet = Set<Int>()
        for r in 0..<rowCount {
            for c in 0..<colCount {
                if hasTree(row: r, col: c) {
                    treeSet.insert(r * colCount + c)
                }
            }
        }
        return treeSet
    }
    
    /// Check if a position has a tree using a pre-built set
    func hasTree(row: Int, col: Int, treeSet: Set<Int>) -> Bool {
        guard row >= 0 && row < rowCount,
              col >= 0 && col < colCount else {
            return false
        }
        return treeSet.contains(row * colCount + col)
    }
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
        let treeSet = grid.buildTreeSet()
        
        func hasTree(row: Int, col: Int) -> Bool {
            return grid.hasTree(row: row, col: col, treeSet: treeSet)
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

/// Counts squares including rotated ones
struct RotatedSquareCounter {
    let grid: Grid
    
    init(grid: Grid) {
        self.grid = grid
    }
    
    /// Count all valid squares including rotated ones
    /// A square is valid if all four corners contain trees
    func countSquares() -> Int {
        // Build a set of tree positions for O(1) lookup
        let treeSet = grid.buildTreeSet()
        
        func hasTree(row: Int, col: Int) -> Bool {
            return grid.hasTree(row: row, col: col, treeSet: treeSet)
        }
        
        // Track unique squares using their four corners
        var uniqueSquares = Set<Set<Position>>()
        
        // Collect all tree positions
        var treePositions = [(row: Int, col: Int)]()
        for r in 0..<grid.rowCount {
            for c in 0..<grid.colCount {
                if hasTree(row: r, col: c) {
                    treePositions.append((r, c))
                }
            }
        }
        
        // For each pair of trees, consider them as an edge
        // Calculate the other two corners by rotating the edge vector
        for i in 0..<treePositions.count {
            let p1 = treePositions[i]
            
            for j in (i+1)..<treePositions.count {
                let p2 = treePositions[j]
                
                // Vector from p1 to p2
                let dx = p2.col - p1.col
                let dy = p2.row - p1.row
                
                // Rotate 90 degrees counterclockwise: (-dy, dx)
                // perpCol = -dy, perpRow = dx
                let perpCol = -dy
                let perpRow = dx
                
                // p3 = p1 + perp
                let p3Row = p1.row + perpRow
                let p3Col = p1.col + perpCol
                
                // p4 = p2 + perp
                let p4Row = p2.row + perpRow
                let p4Col = p2.col + perpCol
                
                if hasTree(row: p3Row, col: p3Col) && hasTree(row: p4Row, col: p4Col) {
                    let square = Set([
                        Position(p1.row, p1.col),
                        Position(p2.row, p2.col),
                        Position(p3Row, p3Col),
                        Position(p4Row, p4Col)
                    ])
                    uniqueSquares.insert(square)
                }
                
                // Rotate 90 degrees clockwise: (dy, -dx)
                // perpCol = dy, perpRow = -dx
                let perpCol2 = dy
                let perpRow2 = -dx
                
                let p3Row2 = p1.row + perpRow2
                let p3Col2 = p1.col + perpCol2
                
                let p4Row2 = p2.row + perpRow2
                let p4Col2 = p2.col + perpCol2
                
                if hasTree(row: p3Row2, col: p3Col2) && hasTree(row: p4Row2, col: p4Col2) {
                    let square = Set([
                        Position(p1.row, p1.col),
                        Position(p2.row, p2.col),
                        Position(p3Row2, p3Col2),
                        Position(p4Row2, p4Col2)
                    ])
                    uniqueSquares.insert(square)
                }
            }
        }
        
        return uniqueSquares.count
    }
}