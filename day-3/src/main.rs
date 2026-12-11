use std::env;
use std::fmt;
use std::fs::File;
use std::io::{BufRead, BufReader};
 
struct Vec2 {
    x: i32,
    y: i32,
}
 
impl Vec2 {
    fn new<X: Into<i32>, Y: Into<i32>>(x: X, y: Y) -> Self {
        Self {
            x: x.into(),
            y: y.into(),
        }
    }
 
    fn check(&self, map: &Vec<Vec<bool>>, r: usize, c: usize) -> bool {
        // println!(
            // "check({}, {})",
            // i32::try_from(r).expect("r error!") + self.y,
            // i32::try_from(c).expect("c error!") + self.x,
        // );
        map[(i32::try_from(r).expect("r error!") + self.y) as usize][(i32::try_from(c).expect("c error!") + self.x) as usize]
    }
}
 
impl fmt::Debug for Vec2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}
 
fn parse_args() -> Vec<String> {
    env::args().collect()
}
 
fn open_file(path: &str) -> std::io::Result<File> {
    File::open(path)
}
 
fn file_buf(file: File) -> BufReader<File> {
    BufReader::new(file)
}
 
fn parse_char(c: char) -> bool {
    match c {
        '.' => false,
        '#' => true,
        _ => todo!(),
    }
}
 
fn parse_line(line: &str) -> Vec<bool> {
    line.chars().into_iter().map(parse_char).collect()
}
 
fn parse_contents(buf: BufReader<File>) -> Vec<Vec<bool>> {
    buf.lines()
        .map(|l| parse_line(&l.expect("could not parse line")))
        .collect()
}
 
fn min<T: PartialOrd>(x: T, y: T) -> T {
    if x < y { x } else { y }
}
 
fn check_map(map: Vec<Vec<bool>>) -> u32 {
    let mut sum = 0;
 
    for (r, line) in map.iter().enumerate() {
        dbg!(r);
 
        for (c, tile) in line.iter().enumerate() {
            dbg!(c);
 
            if *tile {
                println!();
 
                for size in 2..min(map.len() - r, line.len() - c) {
                    println!();
                    dbg!(size);
 
                    let sizei = i32::try_from(size).expect("size too big");
 
                    for rot in 0..(size - 1) {
                        println!();
                        dbg!(rot);
 
                        let roti = i32::try_from(rot).expect("rot too big");
 
                        let right = Vec2::new(sizei - 1 - roti, roti);
                        dbg!(&right);
 
                        let bottom = Vec2::new(sizei - 1 - roti * 2, sizei - 1);
                        dbg!(&bottom);
 
                        let left = Vec2::new(-roti, sizei - 1 - roti);
                        dbg!(&left);
 
                        if right.check(&map, r, c)
                            && bottom.check(&map, r, c)
                            && left.check(&map, r, c)
                        {
                            sum += 1;
                        }
                    }
 
                    // if map[r+size][c] && map[r][c+size] && map[r+size][c+size] {
                    // sum += 1;
                    // }
                }
            }
        }
    }
 
    sum
}
 
fn main() {
    let args = parse_args();
    let input_file = open_file(&args[1]).expect("couldn't open file!");
    let input_buf = file_buf(input_file);
    let map = parse_contents(input_buf);
 
    // dbg!(&args);
    // dbg!(&input_file);
    // dbg!(&input_buf);
    // dbg!(&map);
 
    let squares = check_map(map);
    println!("squares: {}", squares);
}

