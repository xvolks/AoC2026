use std::{collections::HashMap, env, io, process::exit};

use crate::pathfinding::{CompressedRoom, Point};

mod pathfinding;

#[derive(Debug)]
struct Error {
    message: String,
}

impl Error {
    fn new(message: impl Into<String>) -> Self {
        Error {
            message: message.into(),
        }
    }
}

impl From<io::Error> for Error {
    fn from(value: io::Error) -> Self {
        Self {
            message: value.to_string(),
        }
    }
}

fn main() -> Result<(), Error> {
    println!("Hello, world!");
    let args = env::args();
    let mut prog_name = String::new();
    let mut puzzle_name = String::new();
    for (i, arg) in args.enumerate() {
        match i {
            0 => prog_name = arg,
            1 => puzzle_name = arg,
            _ => eprintln!("Argument #{i} ignored: {arg}"),
        }
    }
    if puzzle_name == "" {
        eprintln!("Usage: {prog_name} <puzzle.txt>");
        exit(1);
    }
    let puzzle = load_puzzle(puzzle_name)?;
    println!("Puzzle: {puzzle:?}");
    Ok(())
}

/// All rooms are square, so just keep track of side size
#[derive(Debug, Clone, PartialEq)]
struct Room {
    size: u16,
    tiles: Vec<char>,
}

enum RoomState {
    RoomFull,
    Vacancy,
}

enum Direction {
    Left,
    Top,
    Right,
    Bottom,
}

impl Room {
    fn new(first_line: impl Into<String>) -> Self {
        let first_line = first_line.into();
        Room {
            size: first_line.len() as u16,
            tiles: first_line.chars().collect(),
        }
    }

    fn append(&mut self, line: impl Into<String>) -> Result<RoomState, Error> {
        let line = line.into();
        let future_len = self.tiles.len() + line.len();
        let max_len = self.size as usize * self.size as usize;
        if future_len <= max_len {
            self.tiles
                .extend_from_slice(&line.chars().collect::<Vec<char>>());
            Ok(if future_len == max_len {
                RoomState::RoomFull
            } else {
                RoomState::Vacancy
            })
        } else {
            Err(Error::new(format!(
                "Room overflow, trying to put {} in room of size {} ({}, {})",
                future_len, max_len, self.size, self.size,
            )))
        }
    }

    // Here I should use the solver from day10, but it's written in Objective-C
    // I don't want to mix languages even it's possible, it's just ugly
    // especially with no legacy code to maintain.
    fn compress(&self) -> CompressedRoom {
        self.solve_4_doors()
    }

    fn expand(&self, from: Direction, round: u8, puzzle: &Puzzle) -> CompressedRoom {
        let size = self.size as usize;
        let mid = size / 2;
        let next_name = match from {
            Direction::Left => self.tiles[mid * size],
            Direction::Top => self.tiles[mid],
            Direction::Right => self.tiles[mid * size + size-1],
            Direction::Bottom => self.tiles[(size-1) * size + mid],
        };
        let next_name = format!("\"{next_name}\"");
        if round == 8 {
            // The mundane mode is needed here, so we use the compressed map
            puzzle.mundane[&next_name].clone()
        } else {
            let deep_room = &puzzle.recursive[&next_name];
            deep_room.expand(from, round+1, puzzle)
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum ParserState {
    None,
    Name,
    NameRead,
    RecursiveRead(Room),
    RecursiveReadOver,
    RecursiveSeparator,
    MundaneRead(Room),
    MundaneReadOver,
    RoomIsOver,
}

#[derive(Debug)]
struct Puzzle {
    recursive: HashMap<String, Room>,
    mundane: HashMap<String, CompressedRoom>,
}

impl Puzzle {
    fn parse(input: String) -> Option<Self> {
        let mut mundane_rooms = HashMap::new();
        let mut recursive_rooms = HashMap::new();
        let mut state = ParserState::None;
        let mut name = String::new();
        for line in input.split("\n") {
            if line.starts_with("Room ") && state == ParserState::None {
                name = line.split_once(" ")?.1.to_string();
                state = ParserState::Name;
            } else if line.len() == 0 && state == ParserState::Name {
                state = ParserState::NameRead;
            } else if state == ParserState::NameRead {
                state = ParserState::RecursiveRead(Room::new(line));
            } else {
                // unplug the state to current, by replacing it by a dummy value
                let current = std::mem::replace(&mut state, ParserState::None);
                state = match current {
                    ParserState::RecursiveRead(mut room) => match room.append(line).ok()? {
                        RoomState::RoomFull => {
                            recursive_rooms.insert(name.clone(), room);
                            ParserState::RecursiveReadOver
                        }
                        // Put it back
                        RoomState::Vacancy => ParserState::RecursiveRead(room),
                    },
                    ParserState::RecursiveReadOver => {
                        if line.len() == 0 {
                            ParserState::RecursiveSeparator
                        } else {
                            eprintln!("Expected empty line after a recursive room reading!");
                            return None;
                        }
                    }
                    ParserState::RecursiveSeparator => ParserState::MundaneRead(Room::new(line)),
                    ParserState::MundaneRead(mut room) => match room.append(line).ok()? {
                        RoomState::RoomFull => {
                            mundane_rooms.insert(name.clone(), room);
                            ParserState::MundaneReadOver
                        }
                        _ => ParserState::MundaneRead(room),
                    },
                    ParserState::MundaneReadOver => {
                        if line.len() == 0 {
                            ParserState::RoomIsOver
                        } else {
                            eprintln!("Expected empty line after a mundane room reading!");
                            return None;
                        }
                    }
                    ParserState::RoomIsOver => {
                        if line.len() == 0 {
                            ParserState::None
                        } else {
                            eprintln!("Expected empty line before a new room!");
                            return None;
                        }
                    }
                    _ => {
                        unreachable!();
                    }
                };
            }
        }
        Some(Self {
            recursive: recursive_rooms,
            mundane: mundane_rooms
                .iter()
                .map(|(k, v)| {
                    println!("Compressing room `{k}`");
                    (k.clone(), v.compress())
                })
                .collect(),
        })
    }
}

fn load_puzzle(filename: String) -> Result<Puzzle, Error> {
    let input_data = std::fs::read_to_string(&filename)?;

    Puzzle::parse(input_data).ok_or(Error::new("Parsing failed"))
}
