use itertools::Itertools;
use rust_util::Day;
use std::{collections::VecDeque, error::Error, fmt::Display};

pub struct Solve {
    codes: Vec<String>,
}
impl TryFrom<String> for Solve {
    type Error = Box<dyn Error>;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Ok(Solve {
            codes: value.lines().map(|s| s.trim().to_string()).collect(),
        })
    }
}

fn sift_match(len: usize, code: &str) -> bool {
    let mut ins: Vec<char> = std::iter::repeat_n('?', len).collect();
    for (i, c) in code.chars().enumerate() {
        if ins[i % len] == c || c == '?' {
            continue;
        }
        if ins[i % len] == '?' {
            ins[i % len] = c;
            continue;
        }
        return false;
    }
    return true;
}

fn sift_ins(code: &str) -> usize {
    let mut len = 1;
    loop {
        if sift_match(len, code) {
            return len;
        }
        len += 1;
    }
}

impl Day for Solve {
    fn p1(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
        // Total ins for every barcode
        Ok(Box::new(
            self.codes
                .iter()
                .map(|c| sift_ins(c.as_str()))
                .sum::<usize>(),
        ))
    }

    fn p2(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
        // You don't have a list of codes it's just one code. Strip newlines and concat.
        Ok(Box::new(sift_ins(self.codes.iter().join("").as_str())))
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use test_case::test_case;

    #[test_case("rgbrgbrgbr", 3)]
    #[test_case("?rv", 2)]
    #[test_case("o??v???y", 5)]
    #[test_case("??bg?v??", 4)]
    #[test_case("??b?????", 1)]
    #[test_case("????", 1)]
    #[test_case("vgvb", 4)]
    fn min_instructions(code: &str, expected: usize) {
        assert_eq!(min_ins(code), expected);
    }
}
