use std::{env, fs::read_to_string, collections::HashMap};

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut map = HashMap::<u16, u16>::new();

    for line in read_to_string(&args[1]).unwrap().lines() {
        *map.entry(line.parse().expect("oops!")).or_insert(0) += 1;
    }

    let mut vec: Vec<(&u16, &u16)> = map.iter().collect();
    vec.sort_by(|a, b| b.1.cmp(a.1));

    dbg!(&vec[0..3]);

    let mut greatest = u32::from(*vec[0].0);

    for &entry in vec[1..3].iter() {
        greatest *= u32::from(*entry.0);
    }

    println!("greatest: {greatest}");

    let mut least = u32::from(*vec[vec.len() - 1].0);

    dbg!(&vec[vec.len() - 3 .. vec.len()]);

    for &entry in vec[vec.len() - 3 .. vec.len() - 1].iter() {
        least *= u32::from(*entry.0);
    }

    println!("least: {least}");
}
