use std::fs;

use regex::Regex;

fn main() {
    let content = fs::read_to_string("input/5.txt").unwrap();
    let buttons: Vec<&str> = content.split(" ").collect();

    let possible_instructions = parse_buttons(buttons);

    println!("possible_instructions = {possible_instructions:?}");
}

#[derive(Debug)]
struct PossibleInstructions {
    bksp: bool,
    oct: bool,
    multiply: Vec<u64>,
    divide: Vec<u64>,
    switch: Vec<(char, char)>,
    digits: Vec<u64>,
}

fn parse_buttons(buttons: Vec<&str>) -> PossibleInstructions {
    let mut possible_instructions = PossibleInstructions {
        bksp: buttons.contains(&"bksp"),
        oct: buttons.contains(&"oct"),
        multiply: Vec::new(),
        divide: Vec::new(),
        switch: Vec::new(),
        digits: Vec::new(),
    };

    let multiply_regex = Regex::new(r"\[\*(.*)\]").unwrap();
    let divide_regex = Regex::new(r"\[\/(.*)\]").unwrap();
    let switch_regex = Regex::new(r"\[(.*)->(.*)\]").unwrap();
    let digits_regex = Regex::new(r"\[([0-9])\]").unwrap();

    for button in buttons {
        if let Some(caps) = multiply_regex.captures(button) {
            possible_instructions
                .multiply
                .push(caps[1].parse().unwrap());
        } else if let Some(caps) = divide_regex.captures(button) {
            possible_instructions.divide.push(caps[1].parse().unwrap());
        } else if let Some(caps) = digits_regex.captures(button) {
            possible_instructions.digits.push(caps[1].parse().unwrap());
        } else if let Some(caps) = switch_regex.captures(button) {
            possible_instructions
                .switch
                .push((caps[1].parse().unwrap(), caps[2].parse().unwrap()));
        }
    }

    let depth = 3;
    for digit in possible_instructions.digits{
        
    }
    possible_instructions
}

fn bksp(n: u64) -> u64 {
    let s = n.to_string();
    if s.len() <= 1 {
        return 0;
    }
    return *&s[..s.len() - 1].parse::<u64>().unwrap();
}

fn oct(mut n: u64) -> u64 {
    let mut result = 0;
    let mut pow = 1;
    while n > 0 {
        result += (n & 7) * pow;
        pow *= 10;
        n >>= 3;
    }
    result
}

fn switch(n: u64, orig: char, new: char) -> u64 {
    n.to_string()
        .replace(orig, &new.to_string())
        .parse()
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bksp() {
        assert_eq!(bksp(0), 0);
        assert_eq!(bksp(7), 0);
        assert_eq!(bksp(42), 4);
        assert_eq!(bksp(12345), 1234);
        assert_eq!(bksp(100), 10);
    }

    #[test]
    fn test_oct() {
        assert_eq!(oct(0), 0);
        assert_eq!(oct(7), 7);
        assert_eq!(oct(8), 10);
        assert_eq!(oct(42), 52);
        assert_eq!(oct(511), 777);
        assert_eq!(oct(512), 1000);
    }

    #[test]
    fn test_switch() {
        assert_eq!(switch(123, '2', '9'), 193);
        assert_eq!(switch(1213, '1', '9'), 9293); // toutes les occurrences
        assert_eq!(switch(456, '1', '9'), 456); // chiffre absent
        assert_eq!(switch(101, '1', '0'), 0); // "000" -> 0
        assert_eq!(switch(5, '5', '5'), 5);
    }
}
