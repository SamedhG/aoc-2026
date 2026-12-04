use std::fs::read_to_string;

fn shortest_instruction_count(s: &str) -> usize {
    'main: for i in 1..s.len()+1 {
        let number_of_instances = (s.len() as f64 / i as f64).ceil() as usize;
        for j in 0..i {
            let mut ch = '?';
            for k in 0..number_of_instances {
                if let Some(checking_char) = s.chars().nth(i * k + j) {
                    if checking_char != '?' {
                        if ch == '?' {
                            ch = checking_char
                        } else if ch != checking_char {
                            continue 'main; 
                        }
                    }
                }
            }
        }
        return i;
    }
    panic!("no result found for {}", s);
}

pub(crate) fn star1() -> usize {
    let data: Vec<String> = read_to_string("input/day4")
        .unwrap()
        .lines()
        .map(String::from)
        .collect();
    let mut total = 0;
    for line in data {
        total += shortest_instruction_count(&line);
    }
    println!("Day 4 Star 1: {}", total);
    total
}

pub(crate) fn star2() -> usize {
    let data: String = read_to_string("input/day4").unwrap();
    let input = data.replace("\n", "");
    let instructions = shortest_instruction_count(&input);
    println!("Day 4 Star 1: {}", instructions);
    instructions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shortest_instruction_count_1() {
        assert_eq!(shortest_instruction_count("?r?"), 1);
    }
    #[test]
    fn test_shortest_instruction_count_2() {
        assert_eq!(shortest_instruction_count("??r?oor"), 4);
    }
    #[test]
    fn test_shortest_instruction_count_3() {
        assert_eq!(shortest_instruction_count("o??v???y"), 5);
    }

    #[test]
    fn test_shortest_instruction_count_4() {
        assert_eq!(shortest_instruction_count("?rv"), 2);
    }
    #[test]
    fn test_shortest_instruction_count_5() {
        assert_eq!(shortest_instruction_count("??bg?v??"), 4);
    }
    #[test]
    fn test_shortest_instruction_count_6() {
        assert_eq!(shortest_instruction_count("??b?????"), 1);
    }
    #[test]
    fn test_shortest_instruction_count_7() {
        assert_eq!(shortest_instruction_count("bg"), 2);
    }
}

