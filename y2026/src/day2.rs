use rust_util::Day;
use std::{collections::HashMap, error::Error, fmt::Display};

pub struct Solve {
    tape: Vec<i8>,
}
impl TryFrom<String> for Solve {
    type Error = Box<dyn Error>;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Ok(Solve {
            tape: Solve::translate(&value),
        })
    }
}
impl Solve {
    fn translate(tape_str: &str) -> Vec<i8> {
        tape_str
            .chars()
            .filter_map(|c| match c {
                'r' => Some(0),
                'o' => Some(1),
                'y' => Some(2),
                'g' => Some(3),
                'b' => Some(4),
                'v' => Some(5),
                _ => None,
            })
            .collect()
    }

    fn dist(tape: &[i8]) -> isize {
        let mut dist: isize = 0;
        let mut pos = 0;
        for d in tape {
            dist += match d - pos {
                x if x > 0 => x,
                x => 6 + x,
            } as isize;
            pos = *d;
        }
        dist
    }

    fn rearrange(tape: &[i8]) -> Vec<i8> {
        let mut ntape = Vec::new();
        let mut bag: HashMap<i8, usize> = tape.iter().fold(HashMap::new(), |mut acc, x| {
            acc.entry(*x).and_modify(|v| *v += 1).or_insert(1);
            acc
        });
        let mut ins = 0; // 'r' -> always start there
        for _ in 0..tape.len() {
            for i in 0..=5 {
                let next_best = ((ins - i) as i8).rem_euclid(6);
                if let Some(ct) = bag.get_mut(&next_best) {
                    *ct -= 1;
                    if *ct == 0 {
                        bag.remove(&next_best);
                    }
                    ntape.push(next_best);
                    ins = next_best;
                    break;
                }
            }
        }
        ntape
    }
}

impl Day for Solve {
    fn p1(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
        Ok(Box::new(Solve::dist(&self.tape)))
    }

    fn p2(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
        Ok(Box::new(Solve::dist(&Solve::rearrange(&self.tape))))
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
