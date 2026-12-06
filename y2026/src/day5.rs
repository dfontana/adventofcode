use rust_util::Day;
use std::{collections::HashSet, error::Error, fmt::Display};

#[derive(Clone)]
enum Button {
    Append(usize),
    Mul(usize),
    Div(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
}

impl From<&str> for Button {
    fn from(value: &str) -> Self {
        let mut op = 0;
        let mut num: usize = 0;
        let mut lhs = 0;
        for c in value.chars() {
            match c {
                '[' => continue,

                ']' => break,
                _ if c == '/' => op = 1,
                _ if c == '*' => op = 2,
                '-' | '>' => {
                    op = 3;
                    lhs = num;
                }
                'o' => return Button::Oct,
                'b' => return Button::Bksp,
                x if c.is_digit(10) => {
                    num = x
                        .to_digit(10)
                        .map(|v| v as usize)
                        .expect(&format!("Was not giving a valid digit: {}", c))
                }
                y => unreachable!("Unknown state: {}", y),
            }
        }

        return match op {
            0 => Button::Append(num),
            1 => Button::Div(num),
            2 => Button::Mul(num),
            3 => Button::Replace(lhs, num),
            x => unreachable!("Dev error, you forgot an op {}", x),
        };
    }
}
impl Button {
    fn eval(&self, acc: usize) -> usize {
        match self {
            Button::Append(v) => acc * 10 + v,
            Button::Mul(v) => acc * v,
            Button::Div(v) => acc / v,
            Button::Replace(a, b) => rep(acc, *a, *b),
            Button::Oct => oct(acc),
            Button::Bksp => acc / 10,
        }
    }
}

struct Tape(Vec<Button>);
impl From<&str> for Tape {
    fn from(value: &str) -> Self {
        Self(value.trim().split(" ").map(Button::from).collect())
    }
}

struct MWave(usize, usize);
impl MWave {
    fn from_btn(button: &Button) -> Self {
        Self(1, button.eval(0))
    }

    fn eval(&self) -> usize {
        self.1
    }

    fn push(&self, button: &Button) -> Self {
        MWave(self.0 + 1, button.eval(self.1))
    }

    fn len(&self) -> usize {
        self.0
    }
}
fn oct(n: usize) -> usize {
    let mut n = n;
    let mut octal = 0;
    let mut place = 1;
    while n > 0 {
        octal += (n % 8) * place;
        n /= 8;
        place *= 10;
    }
    octal
}
fn rep(n: usize, a: usize, b: usize) -> usize {
    if n == 0 && a == 0 {
        return b;
    }
    let mut n = n;
    let mut place = 1;
    let mut new_n = 0;
    while n > 0 {
        let v = n % 10;
        if v == a {
            new_n += b * place;
        } else {
            new_n += v * place;
        }
        n /= 10;
        place *= 10;
    }
    new_n
}

pub struct Solve(Tape);
impl TryFrom<String> for Solve {
    type Error = Box<dyn Error>;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Ok(Solve(Tape::from(value.as_str())))
    }
}
impl Day for Solve {
    fn p1(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
        let mut seen: HashSet<usize> = HashSet::from_iter(vec![0]);
        let mut frontier: Vec<MWave> = vec![MWave(0, 0)];
        while let Some(mwave) = frontier.pop() {
            for button in self.0.0.iter() {
                let new_mwave = mwave.push(&button);
                let val = new_mwave.eval();
                seen.insert(val);
                if new_mwave.len() == 3 {
                    // Don't add to frontier if can't push or already seen that number
                    // as we know more pushes aren't going to yield something new
                    continue;
                }
                frontier.push(new_mwave);
            }
        }
        Ok(Box::new(seen.iter().sum::<usize>()))
    }

    fn p2(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
        let mut seen: HashSet<usize> = HashSet::new();
        for button in self.0.0.clone().iter() {
            explore_button(&self.0.0, &mut seen, MWave::from_btn(button));
        }
        Ok(Box::new(seen.iter().sum::<usize>()))
    }
}

fn explore_button(buttons: &Vec<Button>, seen: &mut HashSet<usize>, mwave: MWave) {
    for button in buttons.iter() {
        let new_mwave = mwave.push(&button);
        let val = new_mwave.eval();
        if val > 9999 {
            // Exceed display size
            continue;
        }
        if seen.contains(&val) {
            // Stop, don't go further into this path
            continue;
        }
        seen.insert(val);
        explore_button(&buttons, &mut *seen, new_mwave);
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use test_case::test_case;

    #[test_case(rep(173, 1, 2), 273)]
    #[test_case(rep(173, 7, 2), 123)]
    #[test_case(rep(173, 3, 2), 172)]
    #[test_case(rep(0, 1, 7), 0)]
    #[test_case(rep(0, 0, 7), 7)]
    fn rep_case(act: usize, exp: usize) {
        assert_eq!(act, exp);
    }

    #[test_case(oct(0), 0)]
    #[test_case(oct(2), 2)]
    #[test_case(oct(8), 10)]
    #[test_case(oct(9), 11)]
    #[test_case(oct(123), 173)]
    #[test_case(oct(173), 255)]
    fn oct_case(act: usize, exp: usize) {
        assert_eq!(act, exp);
    }

    #[test_case("[]", 0)]
    #[test_case("[9]", 9)]
    #[test_case("[9] [bksp]", 0)]
    #[test_case("[*9]", 0)]
    #[test_case("[/9]", 0)]
    #[test_case("[9] [9]", 99)]
    #[test_case("[9] [9] [9->8]", 88)]
    fn eval_case(tape: &str, num: usize) {
        assert_eq!(
            Tape::from(tape)
                .0
                .iter()
                .fold(MWave(0, 0), |mw, v| mw.push(v))
                .1,
            num
        );
    }

    #[test]
    fn examples() {
        let solve = Solve::try_from("[9] [*9] [/2] [1->9] [oct] [bksp]".to_string()).unwrap();
        assert_eq!(solve.p1().unwrap().to_string(), "4268");
        assert_eq!(solve.p2().unwrap().to_string(), "35332647");
    }
}
