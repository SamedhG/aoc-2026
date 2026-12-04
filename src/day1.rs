use std::collections::HashMap;
use std::fs::read_to_string;

fn read(filename: &str) -> Vec<String> {
    read_to_string(filename)
        .unwrap() // panic on possible file-reading errors
        .lines() // split the string into an iterator of string slices
        .map(String::from) // make each slice into a string
        .collect() // gather them together into a vector
}

pub(crate) fn star1() {
    let data = read("input/day1");
    let mut usage = HashMap::new();
    for line in data {
        let parsed_line = line.parse::<i32>().unwrap();
        *usage.entry(parsed_line).or_insert(0) += 1;
    }
    let mut entries: Vec<(i32, i32)> = usage.drain().collect();
    entries.sort_by(|a, b| b.1.cmp(&a.1));
    entries.truncate(3);
    let product = entries.iter().map(|(k, _)| k).product::<i32>();

    println!("Day 1, Star 1: {:?}", product);
}

pub(crate) fn star2() {
    let data = read("input/day1");
    let mut usage = HashMap::new();
    for line in data {
        let parsed_line = line.parse::<i32>().unwrap();
        *usage.entry(parsed_line).or_insert(0) += 1;
    }
    let mut entries: Vec<(i32, i32)> = usage.drain().collect();
    entries.sort_by(|a, b| a.1.cmp(&b.1));
    entries.truncate(3);
    let product = entries.iter().map(|(k, _)| k).product::<i32>();

    println!("Day 1, Star 2: {:?}", product);
}
