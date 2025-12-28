use std::io::BufRead;

pub fn star_one(input: impl BufRead) -> String {
    let mut dial = 50;
    let mut count = 0;
    let lines = input.lines();
    for line in lines {
        let line = line.unwrap();
        let sign = match line.chars().next() {
            Some('L') => -1,
            Some('R') => 1,
            _ => panic!("Bad input {}", &line),
        };

        let amount = line[1..].parse::<i32>().unwrap();

        let dial2 = dial + amount * sign;

        let dial3 = dial2.rem_euclid(100);
        // println!("{dial} + {amount} * {sign} = {dial2} = {dial3}");
        dial = dial3;
        if dial3 == 0 {
            count += 1;
        }
    }
    count.to_string()
}

pub fn star_two(input: impl BufRead) -> String {
    let mut dial = 50;
    let mut count = 0;
    let lines = input.lines();
    for line in lines {
        let line = line.unwrap();
        let sign = match line.chars().next() {
            Some('L') => -1,
            Some('R') => 1,
            _ => panic!("Bad input {}", &line),
        };

        let amount = line[1..].parse::<i32>().unwrap();

        let dial2 = dial + amount * sign;

        count += dial2.abs() / 100;

        if dial2 == 0 {
            count += 1;
        }

        if dial < 0 && dial2 > 0 || dial > 0 && dial2 < 0 {
            count += 1;
        }

        let dial3 = dial2.rem_euclid(100);
        // println!("{line}: {dial} + {amount} * {sign} = {dial2} = {dial3} ({count})");
        dial = dial3;
    }
    count.to_string()
}

#[cfg(test)]
mod tests {
    use super::{star_one, star_two};
    use std::io::Cursor;

    #[test]
    fn test_star_one() {
        assert_eq!(
            star_one(Cursor::new(
                b"L68
L30
R48
L5
R60
L55
L1
L99
R14
L82
"
            )),
            "3"
        );
    }

    #[test]
    fn test_star_two() {
        assert_eq!(
            star_two(Cursor::new(
                b"L68
L30
R48
L5
R60
L55
L1
L99
R14
L82
"
            )),
            "6"
        );
    }
}
