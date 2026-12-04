use std::cmp::{min, max};
use std::fs::read_to_string;

fn read(filename: &str) -> Vec<Vec<char>> {
    read_to_string(filename)
        .unwrap()
        .lines()
        .map(|line| line.chars().collect())
        .collect()
}

fn largest_square(data: &Vec<Vec<char>>, x: usize, y: usize) -> usize {
    let width = data[0].len();
    let height = data.len();
    min(width - x, height - y) - 1
}

fn find_squares(data: &Vec<Vec<char>>, x: usize, y: usize) -> i32 {
    let mut count = 0;
    let largest = largest_square(data, x, y);
    for size in 1..=largest {
        if data[y][x] == '#'
            && data[y][x + size] == '#'
            && data[y + size][x] == '#'
            && data[y + size][x + size] == '#'
        {
            count += 1;
        }
    }
    count
}

pub(crate) fn star1() -> i32{
    let data = read("input/day3");
    let mut count = 0;
    for (y, line) in data.iter().enumerate() {
        for (x, spot) in line.iter().enumerate() {
            if spot == &'#' {
                count += find_squares(&data, x, y);
            }
        }
    }
    println!("Day 3, Star 1: {}", count);
    count
}

// given X, y is top corner, what how many squares in the data, allowing for rotations
fn find_squares_with_rotations(data: &Vec<Vec<char>>, x: usize, y: usize) -> i32 {
    let mut count = 0;
    let height = data.len();
    let width = data[0].len();
    let largest = max(width, height);
    for size in 1..=largest {
        for rotation in 0..largest {
            if y + size + rotation >= width || x + size >= height {
                continue;
            }
            let tlx = x + size;
            let tly = y + rotation;
            if data[tly][tlx] != '#' {
                continue;
            }

            if x < rotation {
                continue;
            }
            let brx = x - rotation;
            let bry = y + size;
            if data[bry][brx] != '#' {
                continue;
            }

            let blx = x + size - rotation;
            let bly = y + size + rotation;
            if data[bly][blx] != '#' {
                continue;
            }
            count +=1;
        }
        
    }
    count
}

fn s2_help(data: Vec<Vec<char>>) -> i32 {
    let mut count = 0;
    for (y, line) in data.iter().enumerate() {
        for (x, spot) in line.iter().enumerate() {
            if spot == &'#' {
                let square_count = find_squares_with_rotations(&data, x, y);
                count += square_count;
            }
        }
    }
    count
}


pub(crate) fn star2() {
    let data = read("input/day3");
    let count = s2_help(data);
    println!("Day 3, Star 2: {}", count);
}

#[cfg(test)]
mod test {
    
    #[test]
    fn star1() {
        assert_eq!(super::star1(), 374);
    }
    #[test]
    fn test_1() {
        let data = Vec::from([
            Vec::from(['.', '#', '.', '.', '.']),
            Vec::from(['.', '.', '.', '.', '#']),
            Vec::from(['.', '.', '.', '.', '.']),
            Vec::from(['#', '.', '.', '.', '.']),
            Vec::from(['.', '.', '.', '#', '.']),
        ]);
        assert_eq!(super::find_squares_with_rotations(&data, 1, 0), 1);
    }
    #[test]
    fn test_2() {
        let data = Vec::from([
            Vec::from(['.', '.', '#', '.', '.']),
            Vec::from(['.', '.', '.', '.', '.']),
            Vec::from(['#', '.', '.', '.', '#']),
            Vec::from(['.', '.', '.', '.', '.']),
            Vec::from(['.', '.', '#', '.', '.']),
        ]);
        assert_eq!(super::find_squares_with_rotations(&data, 2, 0), 1);
    }

    #[test]
    fn test_3() {
        let data = Vec::from([
            Vec::from(['#', '.', '#', '#', '#']),
            Vec::from(['.', '#', '#', '.', '#']),
            Vec::from(['#', '#', '.', '#', '#']),
            Vec::from(['.', '#', '.', '#', '.']),
            Vec::from(['.', '#', '#', '.', '#']),
        ]);

        assert_eq!(super::s2_help(data), 5);
        
        let data = Vec::from([
            Vec::from(['#', '#', '#', '#', '#', '#', '#']),
            Vec::from(['#', '#', '#', '#', '#', '#', '#']),
            Vec::from(['#', '#', '#', '#', '#', '#', '#']),
            Vec::from(['#', '#', '#', '#', '#', '#', '#']),
            Vec::from(['#', '#', '#', '#', '#', '#', '#']),
            Vec::from(['#', '#', '#', '#', '#', '#', '#']),
            Vec::from(['#', '#', '#', '#', '#', '#', '#']),
        ]);

        assert_eq!(super::s2_help(data), 196);
    }



}
