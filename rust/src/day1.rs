use anyhow::Result;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::process;

fn open(filename: &str) -> Result<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}

fn init_map(caixa: Box<dyn BufRead>, map: &mut HashMap<usize, usize>) {
    for line in caixa.lines() {
        match line {
            Err(_) => eprint!("Failed to read Line"),
            Ok(str_id) => {
                let id: usize = str_id.trim().parse().unwrap();
                *map.entry(id).or_insert(0) += 1;
            }
        }
    }
}

fn main() {
    let caixa: Box<dyn BufRead>;
    match open("../data/day1.txt") {
        Err(err) => {
            eprintln!("Failed to open {err}");
            process::exit(1);
        }
        Ok(c) => caixa = c,
    }

    let mut map: HashMap<usize, usize> = HashMap::new();

    init_map(caixa, &mut map);

    let mut list: Vec<(usize, usize)> = Vec::new();

    for (key, value) in &map {
        let t = (key.clone(), value.clone());
        list.push(t);
    }

    list.sort_by(|a, b| b.1.cmp(&a.1));

    let top3: &[(usize, usize)] = &list[..3];
    let bot3: &[(usize, usize)] = &list[list.len() - 3..];

    let top_result: usize = top3.into_iter().map(|(a, b)| a).product();
    let bot_result: usize = bot3.into_iter().map(|(a, b)| a).product();

    println!("top3: {top_result}");
    println!("bot3: {bot_result}");
}
