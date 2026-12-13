use itertools::Itertools;
use rust_util::Day;
use std::{error::Error, fmt::Display};

enum Condition {
    GT(isize),
    LT(isize),
}
enum Op {
    Add(isize),
    SubR(isize),
    SubL(isize),
}
struct Instruction {
    op: Op,
    condition: Option<Condition>,
}
pub struct Solve {
    program: Vec<Instruction>,
}
impl TryFrom<String> for Solve {
    type Error = Box<dyn Error>;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Ok(Solve {
            program: value.trim().lines().map(parse_line).collect(),
        })
    }
}
fn parse_line(raw: &str) -> Instruction {
    let raw = raw.trim().strip_prefix("acc = ").unwrap();
    let (raw, condition) = if let Some((raw, cnd)) = raw.split_once(" if ") {
        let (dir, v) = cnd
            .split_whitespace()
            .skip(1)
            .take(2)
            .collect_tuple()
            .unwrap();
        let value = v.parse::<isize>().unwrap();
        match dir {
            ">" => (raw, Some(Condition::GT(value))),
            "<" => (raw, Some(Condition::LT(value))),
            x => unreachable!("condition: {x}"),
        }
    } else {
        (raw, None)
    };
    let (lhs, op, rhs) = raw.split_whitespace().take(3).collect_tuple().unwrap();
    let op = match (lhs, op, rhs) {
        ("acc", "-", rhs) => Op::SubR(rhs.parse::<isize>().unwrap()),
        (lhs, "-", "acc") => Op::SubL(lhs.parse::<isize>().unwrap()),
        ("acc", "+", rhs) => Op::Add(rhs.parse::<isize>().unwrap()),
        (lhs, "+", "acc") => Op::Add(lhs.parse::<isize>().unwrap()),
        _ => unreachable!("unable to parse operation"),
    };
    Instruction { op, condition }
}

fn eval(program: &Vec<Instruction>, seed: isize) -> isize {
    let mut acc = seed;
    for ins in program {
        if let Some(cnd) = &ins.condition {
            if !match cnd {
                Condition::GT(y) => acc > *y,
                Condition::LT(y) => acc < *y,
            } {
                continue;
            }
        }
        match ins.op {
            Op::Add(x) => acc += x,
            Op::SubR(x) => acc -= x,
            Op::SubL(x) => acc = x - acc,
        }
    }
    acc
}

impl Day for Solve {
    fn p1(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
        Ok(Box::new(eval(&self.program, 2026)))
    }

    fn p2(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
        // How many seeds produce 2026?
        Ok(Box::new(1))
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use test_case::test_case;

    const EX: &str = "
        acc = acc + 48 if acc < 460
        acc = 1538 - acc
        acc = 2109 - acc if acc > 1055
        acc = acc + 513
        acc = acc + -8 if acc > 1554
        acc = 3937 - acc
        acc = 4773 - acc if acc > 2385
        acc = acc + 1 if acc > 2380
        acc = 4765 - acc if acc < 2382
        acc = acc + -1 if acc < 2384
        acc = 4769 - acc if acc < 2385
        acc = acc + -359
    ";

    #[test_case(EX, 3545)]
    fn p1(program: &str, location_id: isize) {
        let solve = Solve::try_from(program.to_string()).unwrap();
        assert_eq!(
            format!("{}", solve.p1().unwrap()).parse::<isize>().unwrap(),
            location_id
        );
    }
}
