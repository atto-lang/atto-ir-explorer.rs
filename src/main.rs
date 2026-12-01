use std::io::{self, Read};
use std::process::ExitCode;

fn rows(input: &str) -> impl Iterator<Item = (usize, Vec<&str>)> {
    input.lines().enumerate().filter_map(|(i, line)| {
        let line = line.trim();
        (!line.is_empty() && !line.starts_with('#'))
            .then(|| (i + 1, line.split_ascii_whitespace().collect()))
    })
}

use std::collections::{BTreeMap, BTreeSet};
#[derive(Default)]
struct Block {
    instructions: Vec<String>,
    targets: BTreeSet<String>,
}
fn run(input: &str, args: &[String]) -> Result<String, String> {
    let [selected] = args else {
        return Err("usage: atto-ir-explorer BLOCK".into());
    };
    let mut blocks = BTreeMap::<&str, Block>::new();
    let records: Vec<_> = rows(input).collect();
    for (line, f) in &records {
        if let ["block", name] = f.as_slice() {
            if blocks.insert(name, Block::default()).is_some() {
                return Err(format!("line {line}: repeated block"));
            }
        }
    }
    for (line, f) in &records {
        match f.as_slice() {
            ["block", _] => {}
            ["insn", name, op @ ..] if !op.is_empty() => blocks
                .get_mut(name)
                .ok_or_else(|| format!("line {line}: unknown block"))?
                .instructions
                .push(op.join(" ")),
            ["edge", from, to] if blocks.contains_key(to) => {
                blocks
                    .get_mut(from)
                    .ok_or_else(|| format!("line {line}: unknown source block"))?
                    .targets
                    .insert((*to).into());
            }
            _ => {
                return Err(format!(
                    "line {line}: invalid IR record or unknown edge target"
                ))
            }
        }
    }
    let block = blocks
        .get(selected.as_str())
        .ok_or("unknown requested block")?;
    let mut out = format!("{selected}:\n");
    for insn in &block.instructions {
        out.push_str(&format!("  {insn}\n"))
    }
    out.push_str(&format!(
        "successors: {}\n",
        block.targets.iter().cloned().collect::<Vec<_>>().join(", ")
    ));
    Ok(out)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut input = String::new();
    let result = io::stdin()
        .read_to_string(&mut input)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|_| run(&input, &args));
    match result {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example() {
        assert_eq!(
            run(include_str!("../examples/input.txt"), &["entry".to_owned()]).unwrap(),
            "entry:\n  add %a %b\n  br done\nsuccessors: done\n"
        );
    }
    #[test]
    fn rejects_bad_input() {
        assert!(run("block entry\nedge entry missing", &["entry".to_owned()]).is_err());
    }
}
