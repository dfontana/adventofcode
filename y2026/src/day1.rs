use itertools::Itertools;
use rust_util::Day;
use std::{collections::HashMap, error::Error, fmt::Display};

pub struct Solve {
    ids: HashMap<usize, usize>,
}
impl TryFrom<String> for Solve {
    type Error = Box<dyn Error>;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        // Value == list of ids (one per line)
        // no idea what each id means
        // find 3 most common ids
        Ok(Solve {
            ids: value
                .lines()
                .map(|s| s.trim().parse::<usize>().expect("Did not get usize as str"))
                .fold(HashMap::<usize, usize>::new(), |mut acc, id| {
                    acc.entry(id).and_modify(|e| *e += 1).or_insert(1);
                    return acc;
                }),
        })
    }
}
impl Day for Solve {
    fn p1(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
        let v = self
            .ids
            .iter()
            .sorted_by_key(|e| e.1)
            .rev()
            .take(3)
            .map(|e| e.0)
            .fold(1 as usize, |acc, e| acc * *e);
        Ok(Box::new(v))
    }

    fn p2(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
        let v = self
            .ids
            .iter()
            .sorted_by_key(|e| e.1)
            .take(3)
            .map(|e| e.0)
            .fold(1 as usize, |acc, e| acc * *e);
        Ok(Box::new(v))
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn example() {
        let input = "".to_string();
        let solve = Solve::try_from(input).unwrap();
        assert_eq!(
            format!("{}", solve.p1().unwrap()).parse::<i64>().unwrap(),
            1
        );
        assert_eq!(
            format!("{}", solve.p2().unwrap()).parse::<i64>().unwrap(),
            1
        );
    }
}
