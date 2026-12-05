use std::fs;
use std::collections::HashSet;

#[derive(Debug)]
enum Command {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace(i32, i32),
    Oct,
    Bksp
}

enum CommandResult {
    Changed(i32),
    Unchanged
}

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();

    let cmds: Vec<Command> = input
        .split(" ")
        .map(|s| str_to_command(s))
        .collect();

    let mut nums: HashSet<i32> = HashSet::new();

    backtrack(0, &mut nums, &cmds);

    println!("{:?}", nums.iter().sum::<i32>());
}

fn backtrack(curr: i32, nums: &mut HashSet<i32>, cmds: &Vec<Command>) {
    if !nums.insert(curr) {
        return;
    }

    for cmd in cmds {
        let result = do_command(curr, cmd);

        match result {
            CommandResult::Changed(n_curr) => backtrack(n_curr, nums, cmds),
            CommandResult::Unchanged => continue
        }
    }
}

fn str_to_command(mut s: &str) -> Command {
    s = &s[1..s.len()-1];

    let first_char = s.chars().next().unwrap();

    if first_char.is_digit(10) {
        if s.contains("->") {
            let mut s_split = s.split("->");

            let d1: i32 = s_split.next().unwrap().parse().unwrap();
            let d2: i32 = s_split.next().unwrap().parse().unwrap();

            return Command::Replace(d1, d2);
        }

        return Command::Append(s.parse().unwrap());
    } else if first_char == '*' {
        return Command::Multiply(s[1..].parse().unwrap());
    } else if first_char == '/' {
        return Command::Divide(s[1..].parse().unwrap());
    } else if first_char == 'o' {
        return Command::Oct;
    } else if first_char == 'b' {
        return Command::Bksp;
    } else {
        panic!("what")
    }
}

fn do_command(curr: i32, cmd: &Command) -> CommandResult {
    let n_curr = match cmd {
        Command::Append(n) => curr * 10_i32.pow(count_digits(*n)) + n,
        Command::Multiply(n) => curr * n,
        Command::Divide(n) => curr / n,
        Command::Replace(n, k) => {
            let n_s = curr.to_string().replace(&n.to_string(), &k.to_string());
            n_s.parse().unwrap()
        },
        Command::Oct => format!("{:o}", curr).parse().unwrap(),
        Command::Bksp => curr / 10
    };

    if count_digits(n_curr) > 4 {
        return CommandResult::Unchanged;
    }

    CommandResult::Changed(n_curr)
}

fn count_digits(n: i32) -> u32 {
    n.unsigned_abs().checked_ilog10().unwrap_or(0) + 1
}