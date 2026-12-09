use itertools::Itertools;
use rust_util::Day;
use std::{error::Error, fmt::Display};

pub struct Solve {
    seed: Vec<char>,
    start: usize,
    len: usize,
}
impl TryFrom<String> for Solve {
    type Error = Box<dyn Error>;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let mut lines = value.lines();
        let seed = lines
            .next()
            .and_then(|s| s.strip_prefix("Seed: "))
            .unwrap()
            .chars()
            .collect();
        let start = lines
            .next()
            .and_then(|s| s.strip_prefix("Password start: "))
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap();
        let len = lines
            .next()
            .and_then(|s| s.strip_prefix("Password length: "))
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap();
        Ok(Solve { seed, start, len })
    }
}

fn password(seed: &Vec<char>, start: usize, len: usize) -> String {
    let mut buf = seed.clone();
    let mut n = 1;
    while buf.len() < start + len {
        for i in ((n - 1)..=(n + n - 2)).rev() {
            buf.push(buf[i]);
        }
        n += 1;
    }
    buf[(start - 1)..(start - 1) + len].iter().join("")
}

impl Day for Solve {
    fn p1(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
        Ok(Box::new(password(&self.seed, self.start, self.len)))
    }

    fn p2(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
        Ok(Box::new(
            ((self.start + 100000000000000 - 1)..(self.start + 100000000000000 + self.len - 1))
                .map(|v| walk(&self.seed, v))
                .collect::<String>(),
        ))
    }
}

/*

This is about sequences and series.
The question is how can we generate what items are in the sequence in a predictable/constant time?

Start: 13
Len:   3
1234567 1 23 345 4567

Seed is 7 chars long so sequence needs to generate 5 more chars
Each generation adds 1 more char than the last, so the number of iterations
(n) you need is however you sum a sequence whose "step" grows by 1 each time you run it. That's the arithmetic series sum formula; and since our series
starts at 1 we can use the simplified version:

If I need N=5 chars, then the minimum steps I need to run is
ceil((-1+sqrt(1+8*N))/2)

So how many iterations do I need to run to find the start that is
100000000000000 away?

ceil((-1+sqrt(1+8*100000000000000))/2) -> 14,142,136
ceil((-1+sqrt(1+8*60))/2) -> 11

Okay, so we know why this problem gets more expensive but the implementation
you have now already does the minium steps needed. So you aren't saving anything
just yet.

Can I generate an arbitrary step in this sequence?
- Yes because the sequence is just a sliding window over itself that grows & wraps around, multiple times if it has to.
- Hmm but it changes that's not quite right. It extends the sequence each time
  so the window changes composition
- The question is can we trace where each character was copied from originally, so we only have to search from our final (unknown number, but known position) back to the original seed? Effectively we want to reduce the position back to what it was originally
- So if I need position 30+5 (23345)
1234567
       1
        23
          345
             4567
                 56712
                      671233
                            7123345
                                   12334545
                                           233454567

0      12 3  4   5    6     7
How do walk back what each character comes from in the original seed? I need to do 5 searches (the len I'm looking for), and the offset (30) dictates how far back to go. To the earlier equation, we know if we apply that formula, we know how many times the sequence was ran to get a sequence long enough to hit that point. So if we undo it that many times we'll back back at the original seed.

-> So we know what step adds the chunk we're looking for:
  ceil(-1+sqrt(1+8*30)/2) = 7 (optionally that -1 can be added to skip the original seed, so the original seed counts as 0 and not 1)
-> We also know each step is sized N, so we can walk the index forward until we get to where it should start at 7 steps in
  30-seedLEN = 23
  23 - 1 => 22
  22 - 2 => 20
  20 - 3 => 17
  17 - 4 => 13
  13 - 5 => 8
  08 - 6 => 2
  2 -> That's where our number starts (0-based) -> '2' in '7123345'
-> But that requires walking back 14million substractions in the example calc above. We already know how many steps had to be walked to at least get to the start of this offset's block (just floor instead of ceil our equation, and make sure you're plugging in the offset _after_ the seed (30-7 in this example)).
  -> So we just need to skip the "Sum of the first K numbers" here, (K*(K+1))/2
     doing that in one pass means we avoid the cost of the scan and can index straight into our answer
-> We may need to repeat this when the offset is larger than the seed as while we walked to the chunk that contains our key, if the chunk is larger than the seed we have to figure out where the offset in that chunk was copied from -- which is the same problem applied again until we can index into the seed directly
*/
fn walk(seed: &Vec<char>, offset: usize) -> char {
    let mut idx = offset;
    while idx >= seed.len() {
        let mut off_of_seed = idx - seed.len(); // 23
        //
        let mut chunks = ((8 * off_of_seed + 1).isqrt() - 1) / 2;
        // Sum of first 'K' numbers eq. Walk us to the start of the chunk
        off_of_seed -= chunks * (chunks + 1) / 2;
        // Reverse the index since we apply the sequence backards, remmeber
        // that it's in the chunk after the last whole one so add 1 to round up
        chunks += 1;
        idx = (chunks + chunks - 2) - off_of_seed;
    }
    seed[idx]
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn example() {
        let input = "Seed: abcde
Password start: 60
Password length: 8"
            .to_string();
        let solve = Solve::try_from(input).unwrap();
        assert_eq!(format!("{}", solve.p1().unwrap()), "dceacbed");
        assert_eq!(format!("{}", solve.p2().unwrap()), "edebcaac");
    }
}
