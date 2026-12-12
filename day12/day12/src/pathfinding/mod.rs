use std::collections::{HashMap, VecDeque};

use crate::Room;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Point {
    x: i32,
    y: i32,
}

impl Point {
    fn new(x: impl Into<i32>, y: impl Into<i32>) -> Self {
        Self {
            x: x.into(),
            y: y.into(),
        }
    }

    fn left(&self) -> Self {
        Self {
            x: self.x - 1,
            y: self.y,
        }
    }
    fn right(&self) -> Self {
        Self {
            x: self.x + 1,
            y: self.y,
        }
    }
    fn top(&self) -> Self {
        Self {
            x: self.x,
            y: self.y - 1,
        }
    }
    fn bottom(&self) -> Self {
        Self {
            x: self.x,
            y: self.y + 1,
        }
    }
}

impl Room {
    fn char_at(&self, p: &Point) -> char {
        self.tiles[p.y as usize * self.size as usize + p.x as usize]
    }

    fn possible_steps(&self, here: &Point) -> Vec<Point> {
        let steps = vec![here.left(), here.top(), here.right(), here.bottom()];
        let steps: Vec<Point> = steps
            .into_iter()
            // Check in bounds!
            .filter(|p| p.x >= 0 && p.y >= 0 && p.x < self.size as i32 && p.y < self.size as i32)
            .collect();
        let mut possible_steps = vec![];
        for step in steps.iter() {
            if self.char_at(step) == '.' {
                possible_steps.push(*step);
            }
        }
        possible_steps
    }

    pub fn solve_4_doors(&self) -> CompressedRoom {
        let mut costs: HashMap<Direction, usize> = HashMap::new();
        for direction in Direction::ALL {
            let (start, end) = direction.points(self.size);
            if let Some(result) = self.solve(start, end) {
                println!("Found exit for {direction:?} in {} steps.", result.len());
                costs.insert(direction, result.len());
            }
        }
        costs.into()
    }

    fn solve(&self, start: Point, end: Point) -> Option<Vec<Point>> {
        let mut visited = HashMap::new();
        // the start is always in the path, is it?
        let mut queue = VecDeque::new();
        queue.push_back(start);
        // the start point is always visited
        visited.insert(start, start);
        // Starts by removing the `start`, and adding all possible neibourghs
        // repeat until `end` is found or the whole grid have been explored.
        while let Some(current) = queue.pop_front() {
            if current == end {
                // We found the exit!
                // Start reconstructing it from the end (where we are now)
                let mut path = vec![current];
                // Here current needs to be mutable
                let mut current = current;
                // Only the start position has its key and value equal to `start`
                while visited[&current] != current {
                    // get the previous step
                    current = visited[&current];
                    // and add it to the path
                    path.push(current);
                }
                // reverse the path to get it from start to end.
                path.reverse();
                return Some(path);
            }
            let ways = self.possible_steps(&current);
            for way in ways.iter() {
                if !visited.contains_key(way) {
                    visited.insert(*way, current);
                    queue.push_back(*way);
                }
            }
        }
        None
    }
}

// From README:
// If we order the possible traversals like this (pseudo-clockwise):
// - top <--> right
// - right <--> bottom
// - bottom <--> left
// - left <--> top
// - top <--> bottom
// - left <--> right
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Direction {
    TopRight,
    RightBottom,
    BottomLeft,
    LeftTop,
    TopBottom,
    LeftRight,
}

impl Direction {
    const ALL: [Direction; 6] = [
        Direction::TopRight,
        Direction::RightBottom,
        Direction::BottomLeft,
        Direction::LeftTop,
        Direction::TopBottom,
        Direction::LeftRight,
    ];

    /// Weird math here
    /// If the map is 5x5, size is 5
    /// but the left index is 0
    /// so the right index is 4 (5-1)
    /// and      mid index is 2
    fn points(&self, size: impl Into<i32>) -> (Point, Point) {
        let size = size.into() - 1; // -1 explained above
        let mid = size / 2;
        match self {
            Direction::TopRight => (Point::new(mid, 0), Point::new(size, mid)),
            Direction::RightBottom => (Point::new(size, mid), Point::new(mid, size)),
            Direction::BottomLeft => (Point::new(mid, size), Point::new(0, mid)),
            Direction::LeftTop => (Point::new(0, mid), Point::new(mid, 0)),
            Direction::TopBottom => (Point::new(mid, 0), Point::new(mid, size)),
            Direction::LeftRight => (Point::new(0, mid), Point::new(size, mid)),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CompressedRoom {
    pub costs: [u8; 6],
}

impl From<HashMap<Direction, usize>> for CompressedRoom {
    fn from(value: HashMap<Direction, usize>) -> Self {
        let mut room = CompressedRoom { costs: [0_u8; 6] };
        for (k, v) in value.iter() {
            let i = match k {
                Direction::TopRight => 0,
                Direction::RightBottom => 1,
                Direction::BottomLeft => 2,
                Direction::LeftTop => 3,
                Direction::TopBottom => 4,
                Direction::LeftRight => 5,
                _ => unreachable!("Not Managed Direction"),
            };
            room.costs[i] = *v as u8;
        }
        room
    }
}
