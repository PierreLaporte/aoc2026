use std::{fmt, fs};

fn main() {
    let content = fs::read_to_string("input/2.txt").unwrap();
    let mut distance = 0;
    let mut colors = content.chars();
    let count = content.chars().count();
    let mut counters = Counters::new();

    let mut current_color = Color::Red;
    for _ in 0..count - 1 {
        let next_color = Color::from(colors.next().unwrap());
        counters.increment(&next_color);
        distance += current_color.distance(&next_color);
        current_color = next_color;
    }
    println!("distance = {distance}");

    let mut optimized_distance = counters.red * 6;
    println!(
        "optimized distance after {} red : {optimized_distance}",
        counters.red
    );
    if counters.violet != 0 {
        optimized_distance += counters.violet * 6 - 1;
        println!(
            "optimized distance after {} violet (removing 1): {optimized_distance}",
            counters.violet
        );
        if counters.blue != 0 {
            optimized_distance += counters.blue * 6 - 1;
            println!(
                "optimized distance after {} blue (removing 1): {optimized_distance}",
                counters.blue
            );
            if counters.green != 0 {
                optimized_distance += counters.green * 6 - 1;
                println!(
                    "optimized distance after {} green (removing 1): {optimized_distance}",
                    counters.green
                );
                if counters.yellow != 0 {
                    optimized_distance += counters.yellow * 6 - 1;
                    println!(
                        "optimized distance after {} yellow (removing 1): {optimized_distance}",
                        counters.yellow
                    );
                    if counters.orange != 0 {
                        optimized_distance += counters.orange * 6 - 1;
                        println!(
                            "optimized distance after {} orange (removing 1): {optimized_distance}",
                            counters.orange
                        );
                    }
                } else {
                    println!("no yellow");
                    if counters.orange != 0 {
                        optimized_distance += counters.orange * 6 - 2;
                        println!(
                            "optimized distance after {} orange (removing 2): {optimized_distance}",
                            counters.orange
                        );
                    }
                }
            } else {
                println!("no green");
                if counters.yellow != 0 {
                    optimized_distance += counters.yellow * 6 - 2;
                    println!(
                        "optimized distance after {} yellow (reomving 2): {optimized_distance}",
                        counters.yellow
                    );
                } else {
                    if counters.orange != 0 {
                        optimized_distance += counters.orange * 6 - 3;
                        println!(
                            "optimized distance after {} orange (removing 3): {optimized_distance}",
                            counters.orange
                        );
                    }
                }
            }
        } else {
            println!("no blue");
            if counters.green != 0 {
                optimized_distance += counters.green * 6 - 2;
                println!(
                    "optimized distance after {} green (removing 2): {optimized_distance}",
                    counters.green
                );
                if counters.yellow != 0 {
                    optimized_distance += counters.yellow * 6 - 1;
                    println!(
                        "optimized distance after {} yellow (removing 1) : {optimized_distance}",
                        counters.yellow
                    );
                    if counters.orange != 0 {
                        optimized_distance += counters.orange * 6 - 1;
                        println!(
                            "optimized distance after {} orange (removing 1) : {optimized_distance}",
                            counters.orange
                        );
                    }
                } else {
                    if counters.orange != 0 {
                        optimized_distance += counters.orange * 6 - 2;
                        println!(
                            "optimized distance after {} orange (removing 2) : {optimized_distance}",
                            counters.orange
                        );
                    }
                }
            } else {
                if counters.yellow != 0 {
                    optimized_distance += counters.yellow * 6 - 3;
                    println!(
                        "optimized distance after {} yellow (removing 3) : {optimized_distance}",
                        counters.yellow
                    );
                } else {
                    if counters.orange != 0 {
                        optimized_distance += counters.orange * 6 - 4;
                        println!(
                            "optimized distance after {} orange (removing 4) : {optimized_distance}",
                            counters.orange
                        );
                    }
                }
            }
        }
    } else {
        println!("no violet");
        if counters.blue != 0 {
            optimized_distance += counters.blue * 6 - 2;
            println!(
                "optimized distance after {} blue (removing 2): {optimized_distance}",
                counters.blue
            );
            if counters.green != 0 {
                optimized_distance += counters.green * 6 - 1;
                println!(
                    "optimized distance after {} green (removing 1): {optimized_distance}",
                    counters.green
                );
            } else {
                if counters.yellow != 0 {
                    println!(
                        "optimized distance after {} yellow (removing 2): {optimized_distance}",
                        counters.yellow
                    );
                    optimized_distance += counters.yellow * 6 - 2;
                } else {
                    if counters.orange != 0 {
                        println!(
                            "optimized distance after {} orange (removing 3): {optimized_distance}",
                            counters.orange
                        );
                        optimized_distance += counters.orange * 6 - 3;
                    }
                }
            }
        } else {
            if counters.green != 0 {
                optimized_distance += counters.green * 6 - 3;
                println!(
                    "optimized distance after {} green (removing 3): {optimized_distance}",
                    counters.green
                );
            } else {
                if counters.yellow != 0 {
                    println!(
                        "optimized distance after {} yellow (removing 4): {optimized_distance}",
                        counters.yellow
                    );
                    optimized_distance += counters.yellow * 6 - 4;
                } else {
                    if counters.orange != 0 {
                        println!(
                            "optimized distance after {} orange (removing 5): {optimized_distance}",
                            counters.orange
                        );
                        optimized_distance += counters.orange * 6 - 5;
                    }
                }
            }
        }
    }

    println!("optimized_distance = {optimized_distance}");
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Color::Red => write!(f, "red"),
            Color::Orange => write!(f, "orange"),
            Color::Yellow => write!(f, "yellow"),
            Color::Green => write!(f, "green"),
            Color::Blue => write!(f, "blue"),
            Color::Violet => write!(f, "violet"),
        }
    }
}
impl From<char> for Color {
    fn from(value: char) -> Self {
        match value {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            other => panic!("unexpected color : {other}"),
        }
    }
}

impl Color {
    fn distance(&self, other: &Color) -> u64 {
        match self {
            Color::Red => match other {
                Color::Red => 6,
                Color::Orange => 1,
                Color::Yellow => 2,
                Color::Green => 3,
                Color::Blue => 4,
                Color::Violet => 5,
            },
            Color::Orange => match other {
                Color::Red => 5,
                Color::Orange => 6,
                Color::Yellow => 1,
                Color::Green => 2,
                Color::Blue => 3,
                Color::Violet => 4,
            },
            Color::Yellow => match other {
                Color::Red => 4,
                Color::Orange => 5,
                Color::Yellow => 6,
                Color::Green => 1,
                Color::Blue => 2,
                Color::Violet => 3,
            },
            Color::Green => match other {
                Color::Red => 3,
                Color::Orange => 4,
                Color::Yellow => 5,
                Color::Green => 6,
                Color::Blue => 1,
                Color::Violet => 2,
            },
            Color::Blue => match other {
                Color::Red => 2,
                Color::Orange => 3,
                Color::Yellow => 4,
                Color::Green => 5,
                Color::Blue => 6,
                Color::Violet => 1,
            },
            Color::Violet => match other {
                Color::Red => 1,
                Color::Orange => 2,
                Color::Yellow => 3,
                Color::Green => 4,
                Color::Blue => 5,
                Color::Violet => 6,
            },
        }
    }
}

struct Counters {
    red: u64,
    orange: u64,
    yellow: u64,
    green: u64,
    blue: u64,
    violet: u64,
}

impl Counters {
    fn new() -> Self {
        Self {
            red: 0,
            orange: 0,
            yellow: 0,
            green: 0,
            blue: 0,
            violet: 0,
        }
    }
    fn increment(&mut self, c: &Color) {
        match c {
            Color::Red => self.red += 1,
            Color::Orange => self.orange += 1,
            Color::Yellow => self.yellow += 1,
            Color::Green => self.green += 1,
            Color::Blue => self.blue += 1,
            Color::Violet => self.violet += 1,
        }
    }
}
