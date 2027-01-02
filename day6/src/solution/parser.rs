use regex::Regex;
use std::{io::BufRead, sync::LazyLock};

pub fn parse_input<R: BufRead>(reader: R) -> impl Iterator<Item = Instruction> {
    let it = reader
        .lines()
        .map(|s| s.expect("Could not get line"))
        .map(|s| parse_instruction(&s));

    it
}

fn parse_instruction(line: &str) -> Instruction {
    static RE_LIGHT_ID: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new("(?P<ID>[0-9]{1,})-(?P<OTHER>[0-9,]{1,})").expect("Could not compile regex")
    });
    static RE_OTHER_LIGHTS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new("[0-9]{1,}").expect("Could not compile regex"));

    // parse light id
    let cap = RE_LIGHT_ID.captures(line).unwrap();
    let light_id = cap["ID"].parse().unwrap();
    let others = &cap["OTHER"];

    // parse other lights
    let other_lights = RE_OTHER_LIGHTS
        .find_iter(others)
        .map(|m| m.as_str())
        .map(|s| s.parse().unwrap())
        .collect();

    Instruction {
        light_id,
        other_lights,
    }
}

pub struct Instruction {
    pub light_id: usize,
    pub other_lights: Vec<usize>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_instructions() {
        let input = "1026-679,965,1168,420";
        let instruction = parse_instruction(input);

        assert_eq!(1026, instruction.light_id);
        assert_eq!(4, instruction.other_lights.len());
        assert_eq!(679, instruction.other_lights[0]);
        assert_eq!(965, instruction.other_lights[1]);
        assert_eq!(1168, instruction.other_lights[2]);
        assert_eq!(420, instruction.other_lights[3]);
    }
}
