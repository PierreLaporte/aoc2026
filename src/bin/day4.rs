use clap::{Parser, ValueEnum};
use std::fs;

#[derive(Clone, Copy, Debug, ValueEnum)]
enum Algo {
    /// Énumère tous les remplissages des `?` et cherche la plus petite période
    Brute,
    /// Vérifie, pour chaque taille k, que chaque colonne a au plus une couleur connue
    Group,
}

#[derive(Parser)]
struct Args {
    /// Algorithme à utiliser
    #[arg(short, long, value_enum, default_value_t = Algo::Brute)]
    algo: Algo,
}

fn main() {
    let args = Args::parse();
    let content = fs::read_to_string("input/4.txt").unwrap();

    let solve: fn(&[u8]) -> usize = match args.algo {
        Algo::Brute => min_instructions,
        Algo::Group => min_instructions_group_algorithm,
    };

    let barcodes: Vec<&str> = content.lines().collect();

    let mut result = 0;
    for barcode in &barcodes {
        result += solve(barcode.as_bytes());
    }
    println!("result = {result}");

    let single_barcode = barcodes.join("");
    let single_barcode_result = solve(single_barcode.as_bytes());
    println!("single barcode result = {single_barcode_result}");
}

fn min_instructions_group_algorithm(line: &[u8]) -> usize {
    (1..=line.len())
        .find(|&k| {
            (0..k).all(|r| {
                // exemple : on test k = 3
                // on commence a r = 0, on itère sur line[0] puis line[3] puis line[6], en retirant les ?
                let mut known = line[r..].iter().step_by(k).filter(|&&c| c != b'?');
                // on extrait la première valeur de l'itérateur, qui est celle qu'on doit retrouver a chaque
                // step pour que ca marche.
                match known.next() {
                    None => true,
                    Some(&first) => known.all(|&c| c == first),
                }
            })
        })
        .unwrap_or(1)
}

fn min_instructions(line: &[u8]) -> usize {
    let alphabet = b"royvgb";

    if is_one_instruction(line) {
        return 1;
    }

    let mut smallest_instruction_count = line.len();
    par_for_each_fill(&line, alphabet, |i| {
        let smallest_period = smallest_period(i);
        if smallest_period < smallest_instruction_count {
            smallest_instruction_count = smallest_period;
        }
    });
    smallest_instruction_count
}

fn is_one_instruction(line: &[u8]) -> bool {
    let mut first_char_found = b'*';
    for &char in line {
        if char == b'?' {
            continue;
        } else {
            if first_char_found == b'*' {
                first_char_found = char;
            } else if char != first_char_found {
                return false;
            }
        }
    }
    return true;
}

fn par_for_each_fill<F: FnMut(&[u8])>(template: &[u8], alphabet: &[u8], mut f: F) {
    let holes: Vec<usize> = template
        .iter()
        .enumerate()
        .filter(|&(_, &c)| c == b'?')
        .map(|(i, _)| i)
        .collect();

    let mut buf = template.to_vec();
    if holes.is_empty() {
        f(&buf);
        return;
    }
    if alphabet.is_empty() {
        return;
    }

    let mut idx = vec![0usize; holes.len()];
    for &p in &holes {
        buf[p] = alphabet[0];
    }
    loop {
        f(&buf);
        let mut j = holes.len();
        loop {
            if j == 0 {
                return;
            }
            j -= 1;
            idx[j] += 1;
            if idx[j] < alphabet.len() {
                buf[holes[j]] = alphabet[idx[j]];
                break;
            } else {
                idx[j] = 0;
                buf[holes[j]] = alphabet[0];
            }
        }
    }
}

fn smallest_period(s: &[u8]) -> usize {
    for k in 1..s.len() {
        if (k..s.len()).all(|i| s[i] == s[i - k]) {
            return k;
        }
    }
    return s.len();
}
