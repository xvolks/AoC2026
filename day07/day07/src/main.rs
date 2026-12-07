use std::collections::HashMap;
use std::fs;
use std::process::exit;

fn read_file(filename: &str) -> String {
    String::from_utf8(fs::read(filename).expect("Cannot read file")).expect("UTF8?")
}

#[derive(Clone, Debug)]
enum Position {
    Absolute { x: i64, y: i64 },
    Relative { from: String, dx: i64, dy: i64 },
    Between { from: String, and: String },
}

#[derive(Clone, Debug)]
struct Point {
    name: String,
    position: Position,
}

impl Point {
    fn new(name: &str, position: Position) -> Self {
        Self {
            name: name.to_string(),
            position,
        }
    }

    fn mutate_to_abs(&mut self, x: i64, y: i64) {
        self.position = Position::Absolute { x, y };
    }
}

#[derive(Clone, Debug)]
struct Puzzle {
    points: Vec<Point>,
}

impl Puzzle {
    fn parse_input(filename: &str) -> Self {
        let mut points = vec![];
        let content = read_file(filename);
        for line in content.split("\n") {
            if line.is_empty() {
                continue;
            }
            let words: Vec<&str> = line.split(" ").collect();
            let name = words[0];
            let w3 = words[3];
            match words[2] {
                "at" => {
                    let (x, y) = w3.split_once(",").expect("Expected x,y in Absolute case");
                    points.push(Point::new(
                        name,
                        Position::Absolute {
                            x: x.parse().expect("Invalid integer!"),
                            y: y.parse().expect("Invalid integer!"),
                        },
                    ));
                }
                "between" => {
                    let from = w3;
                    let and = words[5];
                    points.push(Point::new(
                        name,
                        Position::Between {
                            from: from.to_string(),
                            and: and.to_string(),
                        },
                    ));
                }
                _ => {
                    if w3 == "from" {
                        let from = words[4];
                        let (x, y) = words[2]
                            .split_once(",")
                            .expect("Expect x,y in Relative case");
                        points.push(Point::new(
                            name,
                            Position::Relative {
                                from: from.to_string(),
                                dx: x.parse().expect("Invalid integer!"),
                                dy: y.parse().expect("Invalid integer!"),
                            },
                        ));
                    } else {
                        unreachable!();
                    }
                }
            }
        }

        // Should we remove orphan points? (like G in the example)

        Self { points }
    }

    /// Attempt to solve the puzzle
    /// We can consider the Absolute variant of Position as solved
    /// Then the Relative variant is easy to compute if it refers to
    /// an Absolute Point or a chain of Relative variants leading to
    /// and Absolute Position.
    /// The Between variant is roughthly in the same boat, but refers
    /// to 2 other points.
    /// So my best option for now is to start from all Absolute
    /// positions -> search where they are used in Relative and
    /// Between, replace those points by Absolute variants where
    /// possible, else we will need something a bit more clever.
    fn solve(&mut self) {
        loop {
            let abs_pts = self.get_absolute_points();
            let mut solved = 0;
            for point in self.points.iter_mut() {
                match &point.position {
                    Position::Absolute { x, y } => {}
                    Position::Relative { from, dx, dy } => {
                        if abs_pts.contains_key(from) {
                            // Found a solvable point
                            match abs_pts[from].position {
                                Position::Absolute { x, y } => {
                                    point.mutate_to_abs(x + dx, y + dy);
                                }
                                _ => unreachable!(),
                            }
                            solved += 1;
                        }
                    }
                    Position::Between { from, and } => {
                        if abs_pts.contains_key(from) && abs_pts.contains_key(and) {
                            let (x1, y1) = get_abs_coords(&abs_pts[from]);
                            let (x2, y2) = get_abs_coords(&abs_pts[and]);
                            point.mutate_to_abs((x1 + x2) / 2, (y1 + y2) / 2);
                            solved += 1;
                        }
                    }
                }
            }
            if solved == 0 {
                break;
            }
        }

        fn get_abs_coords(point: &Point) -> (i64, i64) {
            match point.position {
                Position::Absolute { x, y } => (x, y),
                _ => unreachable!(),
            }
        }
    }

    fn get_absolute_points(&self) -> HashMap<String, Point> {
        self.points
            .iter()
            .filter(|p| match p.position {
                Position::Absolute { x: _, y: _ } => true,
                _ => false,
            })
            .map(|p| (p.name.clone(), p.clone()))
            .collect::<HashMap<String, Point>>()
    }

    #[allow(dead_code)]
    fn get_relative_points(&self) -> HashMap<String, Point> {
        self.points
            .iter()
            .filter(|p| match p.position {
                Position::Relative {
                    from: _,
                    dx: _,
                    dy: _,
                } => true,
                _ => false,
            })
            .map(|p| (p.name.clone(), p.clone()))
            .collect::<HashMap<String, Point>>()
    }
}

fn main() {
    println!("Hello, world!");
    let mut filename = String::new();
    let mut progname = String::new();
    println!("{:?}", std::env::current_dir());
    for (i, arg) in std::env::args().enumerate() {
        if i == 0 {
            progname = arg;
        } else if i == 1 {
            filename = arg;
        }
    }

    if filename.as_str() == "" {
        println!("Usage: {progname} <puzzle.txt>");
        exit(1);
    }

    let mut puzzle = Puzzle::parse_input(filename.as_str());
    puzzle.solve();
    for point in puzzle.points.iter() {
        if point.name == "SHOVEL" {
            match point.position {
                Position::Absolute { x, y } => {
                    println!("Result: {x},{y}");
                }
                _ => panic!("SHOVEL is not absolute!"),
            }
        }
    }
}
