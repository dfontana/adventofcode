use rust_util::Day;
use std::{error::Error, fmt::Display};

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
fn min_ins(code: &str) -> usize {
    todo!()
}
impl Day for Solve {
    fn p1(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
        Ok(Box::new(1))
    }

    fn p2(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
        Ok(Box::new(1))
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
    fn min_instructions(code: &str, expected: usize) {
        assert_eq!(min_ins(code), expected);
    }
}
