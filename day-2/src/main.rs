use std::{
    env,
    fs::File,
    io::{BufRead, BufReader},
};

static WAYPOINTS: &str = "roybgv";

struct Robot {
    board: String,
    pos: usize,
}

impl Robot {
    fn new() -> Self {
        Self {
            board: WAYPOINTS.to_string().repeat(2),
            pos: 0,
        }
    }

    // fn print_board(&self) {
        // println!("{}", &self.board);
        // println!("{}^", " ".repeat(self.pos));
    // }

    fn inc(&mut self, n: usize) {
        self.pos += n;

        if self.pos + WAYPOINTS.len() + 1 > self.board.len() {
            self.board += WAYPOINTS;
        }
    }

    fn get_next_c(&self, c: char) -> usize {
        self.board[self.pos + 1 ..].find(c).expect("no match") + 1
    }

    fn next_c(&mut self, c: char) {
        self.inc(self.get_next_c(c))
    }
}

fn get_first_line(path: &str) -> std::io::Result<String> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);
    let mut first_line = String::new();
    reader.read_line(&mut first_line)?;

    Ok(first_line)
}

fn rank(c: char) -> u8 {
    match c {
        'r' => 0,
        'o' => 5,
        'y' => 4,
        'g' => 3,
        'b' => 2,
        'v' => 1,
        _ => todo!(),
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut robot = Robot::new();
    let input_str = get_first_line(&args[1]).expect("failed to read file!");
    let mut input_chars: Vec<char> = input_str.trim().chars().collect();

    input_chars.sort_by_key(|&c| rank(c));

    dbg!(&input_chars.iter().collect::<String>());

    for c in input_chars {
        // dbg!();
        // dbg!(i);
        // dbg!(robot.pos);
        // robot.print_board();
        // dbg!(robot.get_next_c(c));

        // println!();
        // dbg!(&robot.board[robot.pos + 1 ..]);
        // dbg!(c);
        // dbg!(robot.pos);

        robot.next_c(c);
    }

    println!("index: {}", robot.pos);
}

