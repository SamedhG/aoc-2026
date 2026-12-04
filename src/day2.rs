use std::fs::read_to_string;

// Pattern: roygbv
//
fn to_rank(symbol: &char) -> i32 {
    match symbol {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid symbol {}", symbol),
    }
}
pub(crate) fn star1() {
    let input = read_to_string("input/day2").unwrap();
    let input = input.trim().to_string();
    let mut current_symbol = 'r';
    let mut distance = 0;
    for instruction in input.chars() {
        let current_rank = to_rank(&current_symbol);
        let instruction_rank = to_rank(&instruction);
        if instruction_rank > current_rank {
            distance += instruction_rank - current_rank;
        } else {
            distance += 6 - (current_rank - instruction_rank);
        }
        current_symbol = instruction;
    }
    println!("Day 2, Star 1: {}", distance);
}

#[derive(Debug)]
struct Counts {
    r: i32,
    o: i32,
    y: i32,
    g: i32,
    b: i32,
    v: i32,
}

pub(crate) fn star2() {
    let input = read_to_string("input/day2").unwrap();
    let input = input.trim().to_string();
    let mut counts = Counts {
        r: 0,
        o: 0,
        y: 0,
        g: 0,
        b: 0,
        v: 0,
    };
    for instruction in input.chars() {
        match instruction {
            'r' => counts.r += 1,
            'o' => counts.o += 1,
            'y' => counts.y += 1,
            'g' => counts.g += 1,
            'b' => counts.b += 1,
            'v' => counts.v += 1,
            _ => panic!("Invalid symbol {}", instruction),
        }
    }
    let distance = counts.r * 6
        + 5
        + (counts.v - 1) * 6
        + 5
        + (counts.b - 1) * 6
        + 4
        + (counts.y - 1) * 6
        + 5
        + (counts.o - 1) * 6;
    println!("Day 2, Star 2: {:?}", distance);
}
