use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::collections::HashMap;
use std::cmp::Reverse;

fn main() -> io::Result<()> {
    let file: File = File::open("src/fixtures/d1p1.txt")?;
    let reader: BufReader<File> = BufReader::new(file);
    

    let mut frequency:HashMap<i32, i32>  = HashMap::new();
    for line in reader.lines() {
        let line: String = line?;
        let id: i32 = line.parse::<i32>().unwrap();
        let id_freq: &mut i32 = frequency.entry(id).or_default();
        *id_freq += 1
    }

    let mut sorted: Vec<(&i32, &i32)> = frequency.iter().collect();
    sorted.sort_unstable_by_key(|&(_, v)| Reverse(v));
    
    
    let mut product: i32 = 1;
    for i in 0..3 {
        // answer wants the top 3 most frequent IDs multiplied together
        product *= sorted[i].0;
    }
    println!("{:?}", product);
    
    
    Ok(())
}

