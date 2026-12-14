use std::ops::RangeInclusive;

trait RangeIntersect {
    fn intersect_with(&self, other: &Self) -> Self;
}

impl RangeIntersect for RangeInclusive<i64> {
    fn intersect_with(&self, other: &Self) -> Self {
        let start = (*self.start()).max(*other.start());
        let end = (*self.end()).min(*other.end());
        start..=end
    }
}
trait MergeRanges {
    fn remove_overlaps(self) -> Vec<RangeInclusive<i64>>;
}

impl<I> MergeRanges for I
where
    I: IntoIterator<Item = RangeInclusive<i64>>,
{
    fn remove_overlaps(self) -> Vec<RangeInclusive<i64>> {
        let mut ranges: Vec<_> = self.into_iter().filter(|r| !r.is_empty()).collect();
        ranges.sort_unstable_by_key(|r| *r.start());

        let mut iter = ranges.into_iter();
        let Some(first) = iter.next() else {
            return Vec::new();
        };

        let mut merged = vec![first];
        for range in iter {
            let last = merged.last_mut().unwrap();
            if *last.end() >= range.start().saturating_sub(1) {
                let new_end = (*last.end()).max(*range.end());
                *last = *last.start()..=new_end;
            } else {
                merged.push(range);
            }
        }
        merged
    }
}
struct Program {
    instructions: Vec<Instruction>,
}
impl Program {
    fn new(instructions: Vec<Instruction>) -> Self {
        Self { instructions }
    }
    fn run(&mut self, mut acc: i64) -> i64 {
        for i in &self.instructions {
            if i.cond.test(acc) {
                acc = i.op.calc(acc);
            }
        }
        acc
    }
}
#[derive(Clone, Copy)]
enum Cond {
    Greater(i64),
    Lower(i64),
    True,
}
impl Cond {
    fn test(self, acc: i64) -> bool {
        match self {
            Cond::Greater(x) => acc > x,
            Cond::Lower(x) => acc < x,
            Cond::True => true,
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Op {
    AccPlus(i64),
    XMinusAcc(i64),
}

impl Op {
    fn calc(self, acc: i64) -> i64 {
        match self {
            Op::AccPlus(x) => acc + x,
            Op::XMinusAcc(x) => x - acc,
        }
    }
}

#[derive(Clone, Copy)]
struct Instruction {
    op: Op,
    cond: Cond,
}
impl Instruction {
    fn from_line(mut line: &str) -> Self {
        let cond: Cond;
        line = line.strip_prefix("acc = ").unwrap();
        let parts = line.split(" if acc ").collect::<Vec<&str>>();
        if parts.len() > 1 {
            let mut c = parts[1].split(" ");
            let op = c.next().unwrap();
            let n = c.next().unwrap().parse::<i64>().unwrap();
            match op {
                ">" => cond = Cond::Greater(n),
                "<" => cond = Cond::Lower(n),
                _ => unreachable!(),
            }
        } else {
            cond = Cond::True;
        }
        let op: Op;
        if let Some(coff) = parts[0].strip_prefix("acc + ") {
            let coff = coff.trim().parse::<i64>().unwrap();
            op = Op::AccPlus(coff)
        } else {
            let num = parts[0]
                .trim()
                .split(" ")
                .next()
                .unwrap()
                .parse::<i64>()
                .unwrap();
            op = Op::XMinusAcc(num);
        }

        Self { cond, op }
    }
    fn back_propagation(&self, range: RangeInclusive<i64>) -> Vec<RangeInclusive<i64>> {
        let prev: RangeInclusive<i64> = match self.op {
            Op::AccPlus(x) => (range.start() - x)..=(range.end() - x),
            Op::XMinusAcc(x) => (x - range.end())..=(x - range.start()),
        };
        let (noop_range, apply_range) = match self.cond {
            Cond::Greater(x) => ((i64::MIN..=x), ((x + 1)..=i64::MAX)),
            Cond::Lower(x) => (x..=i64::MAX, i64::MIN..=(x - 1)),
            Cond::True => return vec![prev],
        };

        vec![
            prev.intersect_with(&apply_range),
            range.intersect_with(&noop_range),
        ]
    }
}

fn main() {
    let instructions = include_str!("./input11.txt")
        .trim()
        .lines()
        .map(Instruction::from_line)
        .collect::<Vec<_>>();
    let mut program = Program::new(instructions);
    let part_1 = program.run(2026);
    println!("{part_1}");
    #[allow(clippy::single_range_in_vec_init)]
    let a: i64 = program
        .instructions
        .into_iter()
        .rev()
        .fold(vec![(2026..=2026)], |acc, x| {
            acc.into_iter()
                .flat_map(|y| x.back_propagation(y))
                .remove_overlaps()
        })
        .into_iter()
        .map(|r| r.end() - r.start() + 1)
        .sum();
    println!("{:?}", a);
}
