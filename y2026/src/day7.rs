use rust_util::Day;
use std::{collections::HashMap, error::Error, fmt::Display};

type Id = String;
#[derive(Debug)]
enum Rule {
    At(isize, isize),
    Between(Id, Id),
    Delta(Id, isize, isize),
}
pub struct Solve {
    rules: HashMap<Id, Rule>,
}
impl TryFrom<String> for Solve {
    type Error = Box<dyn Error>;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Ok(Solve {
            rules: value
                .lines()
                .map(|l| {
                    let (loc_r, rule) = l.split_once(" is ").unwrap();
                    let loc = loc_r.to_string();
                    let (l, r) = rule.split_once(" ").unwrap();
                    match l {
                        "at" => {
                            let (x_r, y_r) = r.split_once(",").unwrap();
                            let x = x_r.parse::<isize>().unwrap();
                            let y = y_r.parse::<isize>().unwrap();
                            (loc, Rule::At(x, y))
                        }
                        "between" => {
                            let (loc_a, loc_b) = r.split_once(" and ").unwrap();
                            (loc, Rule::Between(loc_a.to_string(), loc_b.to_string()))
                        }
                        _ => {
                            let loc_b = r.strip_prefix("from ").unwrap();
                            let (x_dr, y_dr) = l.split_once(",").unwrap();
                            let x_d = x_dr.parse::<isize>().unwrap();
                            let y_d = y_dr.parse::<isize>().unwrap();
                            (loc, Rule::Delta(loc_b.to_string(), x_d, y_d))
                        }
                    }
                })
                .collect(),
        })
    }
}
impl Rule {
    fn push_ops(&self, rules: &mut Vec<Op>) {
        // push onto stack: Operand, Op2, Op1 (rev order)
        match self {
            Rule::At(x, y) => {
                rules.push(Op::R(*x, *y));
            }
            Rule::Between(id_a, id_b) => {
                rules.push(Op::BTWN);
                rules.push(Op::UR(id_b.clone()));
                rules.push(Op::UR(id_a.clone()));
            }
            Rule::Delta(id_a, dx, dy) => {
                rules.push(Op::DELTA(*dx, *dy));
                rules.push(Op::UR(id_a.clone()));
            }
        }
    }
}
#[derive(Debug)]
enum Op {
    R(isize, isize),
    BTWN,
    DELTA(isize, isize),
    UR(String),
}
impl Day for Solve {
    fn p1(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
        let mut rules = vec![];
        self.rules.get("SHOVEL").unwrap().push_ops(&mut rules);
        let mut op_a = None;
        let mut op_b = None;
        loop {
            match rules.pop() {
                None => {
                    // Nothing else? Then op_a must have the result or err
                    if let Some(Op::R(x, y)) = op_a {
                        return Ok(Box::new(format!("{x},{y}")));
                    }
                    return Err("Calculation did not settle".into());
                }
                Some(Op::R(x, y)) => {
                    // set op_a if not set, else op_b. if both set, this is an error.
                    match (&op_a, &op_b) {
                        (None, _) => op_a = Some(Op::R(x, y)),
                        (Some(_), None) => op_b = Some(Op::R(x, y)),
                        _ => return Err("Calc registers full, can't add resolution".into()),
                    }
                }
                Some(Op::UR(id)) => {
                    // Flush registers to the stack, then push rules
                    // Push B then A
                    if let Some(op) = op_b {
                        rules.push(op);
                        op_b = None;
                    }
                    if let Some(op) = op_a {
                        rules.push(op);
                        op_a = None;
                    }
                    self.rules.get(&id).unwrap().push_ops(&mut rules);
                }
                Some(Op::BTWN) => match (op_a, op_b) {
                    (Some(Op::R(ax, ay)), Some(Op::R(bx, by))) => {
                        rules.push(Op::R((ax + bx) / 2, (ay + by) / 2));
                        op_a = None;
                        op_b = None;
                    }
                    _ => return Err("BTWN operand didn't have two ops".into()),
                },
                Some(Op::DELTA(dx, dy)) => match op_a {
                    Some(Op::R(x, y)) => {
                        rules.push(Op::R(x + dx, y + dy));
                        op_a = None;
                    }
                    _ => return Err("op_a register not set or resolved".into()),
                },
            }
        }
    }

    fn p2(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
        // This is at _least_ algebra, and at most systems of equations. Woof.
        Ok(Box::new(1))
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn example() {
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"
            .to_string();
        let solve = Solve::try_from(input).unwrap();
        assert_eq!(format!("{}", solve.p1().unwrap()), "10185,13797");
        assert_eq!(
            format!("{}", solve.p2().unwrap()).parse::<i64>().unwrap(),
            1
        );
    }
}
