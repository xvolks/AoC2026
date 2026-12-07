use std::collections::HashMap;
use std::collections::HashSet;
use std::fmt::Display;
use std::fs;
use std::process::exit;

fn read_file(filename: &str) -> String {
    String::from_utf8(fs::read(filename).expect("Cannot read file")).expect("UTF8?")
}

#[derive(Clone, Debug, PartialEq)]
enum Position {
    Absolute { x: i64, y: i64 },
    Relative { from: String, dx: i64, dy: i64 },
    Between { from: String, and: String },
}

#[derive(Clone, Debug, PartialEq)]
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

impl Display for Puzzle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for point in self.points.iter() {
            let name = &point.name;
            match &point.position {
                Position::Absolute { x, y } => writeln!(f, "{name} is at {x},{y}")?,
                Position::Relative { from, dx, dy } => {
                    let sdx = if *dx >= 0 { "+" } else { "" };
                    let mut sdy = if *dy >= 0 { "+" } else { "" };
                    if name == "SHOVEL" && *dy == 0 {
                        sdy = "-";
                    }
                    writeln!(f, "{name} is {sdx}{dx},{sdy}{dy} from {from}")?
                }
                Position::Between { from, and } => {
                    writeln!(f, "{name} is between {from} and {and}")?
                }
            }
        }
        write!(f, "")
    }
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
                    Position::Absolute { x: _, y: _ } => {}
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
                        } else if abs_pts.contains_key(&point.name) {
                            // Look the other way around.
                            match abs_pts[&point.name].position {
                                Position::Absolute { x, y } => {
                                    point.mutate_to_abs(x - dx, y - dy);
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

    fn detect_same_points(&self) -> Vec<(String, String)> {
        let mut multiples: Vec<(String, String)> = vec![];

        fn add(multiples: &mut Vec<(String, String)>, s1: String, s2: String) {
            // if s1.as_str() == "DCD" || s2.as_str() == "DCD" {
            //     println!("Pushing {s1} {s2}")
            // }
            multiples.push((s1, s2));
        }

        for p0 in self.points.iter() {
            for p1 in self.points.iter() {
                if p0 == p1 {
                    continue;
                }

                match &p0.position {
                    Position::Absolute { x: x0, y: y0 } => match &p1.position {
                        Position::Absolute { x: x1, y: y1 } => {
                            if x0 == x1 && y0 == y1 {
                                add(&mut multiples, p0.name.clone(), p1.name.clone());
                            }
                        }
                        _ => {}
                    },
                    Position::Relative { from, dx, dy } => match &p1.position {
                        Position::Relative {
                            from: f1,
                            dx: dx1,
                            dy: dy1,
                        } => {
                            if from != f1 {
                                if dx == dx1 && dy == dy1 {
                                    // println!("R1:{p0:?}");
                                    // println!("R1:{p1:?}");
                                    add(&mut multiples, from.to_string(), f1.to_string());
                                }
                            } else if p0.name != p1.name {
                                if *dx == -dx1 && *dy == -dy1 {
                                    // println!("R2:{p0:?}");
                                    // println!("R2:{p1:?}");
                                    add(&mut multiples, p0.name.clone(), p1.name.clone());
                                }
                            }
                        }
                        _ => {}
                    },
                    Position::Between { from, and } => match &p1.position {
                        Position::Between { from: f1, and: a1 } => {
                            if from == f1 && and == a1 {
                                // println!("B1:{p0:?}");
                                // println!("B1:{p1:?}");
                                add(&mut multiples, p0.name.clone(), p1.name.clone());
                            } else if from == a1 && and == f1 {
                                // println!("B2:{p0:?}");
                                // println!("B2:{p1:?}");
                                add(&mut multiples, p0.name.clone(), p1.name.clone());
                            }
                        }
                        _ => {}
                    },
                }
            }
        }
        multiples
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

    fn replace_names(&mut self, to_keep: String, to_replace: String) -> usize {
        if to_keep == to_replace {
            return 0;
        }
        let mut occ = 0;
        for point in self.points.iter_mut() {
            if point.name == to_replace {
                occ += 1;
                point.name = to_keep.clone();
            }
            match &point.position {
                Position::Relative { from, dx, dy } => {
                    if *from == to_replace {
                        occ += 1;
                        point.position = Position::Relative {
                            from: to_keep.clone(),
                            dx: *dx,
                            dy: *dy,
                        }
                    }
                }
                Position::Between { from, and } => {
                    if *from == to_replace {
                        occ += 1;
                        point.position = Position::Between {
                            from: to_keep.clone(),
                            and: and.to_string(),
                        }
                    } else if *and == to_replace {
                        occ += 1;
                        point.position = Position::Between {
                            from: from.to_string(),
                            and: to_keep.clone(),
                        }
                    }
                }
                _ => {}
            }
        }
        occ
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
    fs::write("../../puzzle_rebuild.txt", format!("{puzzle}"))
        .expect("Failed to save puzzle_rebuild.txt");

    let doubles = puzzle.detect_same_points();
    let mut new_doubles_keys: HashMap<String, usize> = HashMap::new();
    let mut new_doubles_data: Vec<Vec<String>> = vec![];
    for double in doubles {
        // For the first pass
        // Rule 1: keep shortest name
        // Rule 2: keep 1st one
        let (to_keep, to_replace) = if double.0.len() > double.1.len() {
            (double.1, double.0)
        } else {
            (double.0, double.1)
        };
        if new_doubles_keys.contains_key(&to_replace) {
            let pos_in_data = *new_doubles_keys.get(&to_replace).unwrap();
            new_doubles_keys
                .entry(to_keep.clone())
                .or_insert(pos_in_data);
            new_doubles_data[pos_in_data].push(to_keep.clone());
        } else if new_doubles_keys.contains_key(&to_keep) {
            let pos_in_data = *new_doubles_keys.get(&to_keep).unwrap();
            new_doubles_keys
                .entry(to_replace.clone())
                .or_insert(pos_in_data);
            new_doubles_data[pos_in_data].push(to_replace.clone());
        } else {
            // new_double does not have either
            let len = new_doubles_data.len();
            new_doubles_keys.entry(to_keep.clone()).or_insert(len);
            new_doubles_keys.entry(to_replace.clone()).or_insert(len);
            new_doubles_data.push(vec![to_keep, to_replace]);
        }
        // new_doubles_keys.entry(to_keep).or_insert(new_doubles_data.len());
        // if let Some(vec) = new_doubles.get(to_keep) {
        //     vec.push(to_replace);
        // } else {
        //     for
        // }
        //     .or_insert(vec![])
    }
    // println!("Keep: {} - Replace: {}", to_keep, to_replace);
    // puzzle.replace_names(to_keep, to_replace);
    loop {
        let mut acc = 0;
        for data in new_doubles_data.iter() {
            for i in 1..data.len() {
                let n = puzzle.replace_names(data[0].clone(), data[i].clone());
                acc += n;
                // println!("Replace {} by {} -> {n}", data[i], data[0]);
            }
        }
        println!("------- Did {acc} replacements -----------");
        if acc == 0 {
            break;
        }
    }

    puzzle.solve();
    fs::write("../../puzzle_semi.txt", format!("{puzzle}"))
        .expect("Failed to save puzzle_semi.txt");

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

    // let doubles = puzzle.detect_same_points();
    // for double in doubles {
    //     println!("{} - {}", double.0, double.1);
    // }

    let absolute = puzzle.get_absolute_points();
    // After part1, this shows:
    // Absolute: 223 / 784 nodes
    println!(
        "Absolute: {} / {} nodes",
        absolute.len(),
        puzzle.points.len()
    );

    // test_unsolved_nodes(puzzle.clone());
}

fn test_unsolved_nodes(puzzle: Puzzle) {
    // Part2
    // I've manually (grep) went from X to HNMW -> CTBGHR, FR
    // Can I go back to a solved node?
    let mut names = vec!["KMSR".to_string()];
    let mut used: HashSet<String> = HashSet::new();
    while names.len() > 0 {
        let name = names.remove(0);
        if used.contains(&name) {
            continue;
        }
        used.insert(name.clone());
        println!("Searching point: {name}");

        for pt in puzzle.points.iter() {
            match &pt.position {
                Position::Absolute { x, y } => {
                    if name == pt.name {
                        println!("Result: {name} -> {x},{y}");
                    }
                }
                Position::Relative { from, dx: _, dy: _ } => {
                    if name == pt.name {
                        if !used.contains(from) {
                            names.push(from.clone());
                        }
                    } else if *from == name {
                        if !used.contains(&pt.name) {
                            names.push(pt.name.clone());
                        }
                    }
                }
                Position::Between { from, and } => {
                    let f = from.clone();
                    let a = from.clone();
                    if name == pt.name {
                        if !used.contains(from) {
                            names.push(f);
                        }
                        if !used.contains(and) {
                            names.push(a);
                        }
                    } else if *from == name {
                        if !used.contains(&pt.name) {
                            names.push(pt.name.clone());
                        }
                        if !used.contains(and) {
                            names.push(a);
                        }
                    } else if *and == name {
                        if !used.contains(from) {
                            names.push(f);
                        }
                        if !used.contains(&pt.name) {
                            names.push(pt.name.clone());
                        }
                    }
                }
            }
        }
    }
    for point in puzzle.points.iter() {
        if point.name == "HNMW" {
            match point.position {
                Position::Absolute { x, y } => {
                    println!("Result: {x},{y}");
                }
                _ => {
                    println!("Point: {point:?}");
                }
            }
        }
    }
}
