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

        Self { points }
    }
}

fn main() {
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
    for point in puzzle.points.iter() {
        println!("{point:?}");
    }
    println!("Hello, world!");
}
