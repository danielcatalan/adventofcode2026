use std::{collections::HashSet, io::BufRead};

pub fn solution1<R: BufRead>(reader: R) -> usize {
    reader
        .lines()
        .map(|s| s.expect("could not convert to string from lines"))
        .map(|s| get_min_instructions(&s))
        .sum()
}

pub fn solution2<R: BufRead>(reader: R) -> usize {
    let barcode_iter = reader
        .bytes()
        .map(|b| b.expect("expected convertion to u8"))
        .filter(|b| *b != b'\r')
        .filter(|b| *b != b'\n')
        .map(|b| char::from(b));
    let barcode = String::from_iter(barcode_iter);
    get_min_instructions(&barcode)
}

fn get_min_instructions(barcode: &str) -> usize {
    let max_instructions = barcode.len();

    'instr_loop: for n in 1..=max_instructions {
        let mut instruction_placement: Vec<HashSet<u8>> = vec![HashSet::new(); n];

        for (i, c) in barcode.as_bytes().iter().enumerate() {
            let i = i % n;

            if *c != b'?' {
                instruction_placement[i].insert(*c);
                if instruction_placement[i].len() > 1 {
                    continue 'instr_loop;
                }
            }
        }

        for instr in instruction_placement.iter() {
            if instr.len() > 1 {
                continue 'instr_loop;
            }
        }
        return n;
    }
    max_instructions
}

#[cfg(test)]
mod tests {
    use std::io::BufReader;

    use super::*;

    #[test]
    fn test_solution1() {
        let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        let expected = 16;
        let reader = BufReader::new(input.as_bytes());
        let result = solution1(reader);
        assert_eq!(expected, result);
    }

    #[test]
    fn test_solution2() {
        let input = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        let expected = 16;
        let reader = BufReader::new(input.as_bytes());
        let result = solution2(reader);
        assert_eq!(expected, result);
    }
}
