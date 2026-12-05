use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::collections::HashMap;
use std::cmp::Reverse;


fn get_frequencies(filename: &str) -> io::Result<HashMap<i32, i32>>{
    
    let file: File = File::open(filename)?;
    let reader: BufReader<File> = BufReader::new(file);
    
    let mut frequency:HashMap<i32, i32>  = HashMap::new();
    for line in reader.lines() {
        let line: String = line?;
        let id: i32 = line.parse::<i32>().unwrap();
        let id_freq: &mut i32 = frequency.entry(id).or_default();
        *id_freq += 1
    }

    return Ok(frequency);
}


fn part1(sorted: &Vec<(&i32, &i32)>) -> io::Result<i32> {

    let mut product: i32 = 1;
    for i in 0..3 {
        // answer wants the top 3 most frequent IDs multiplied together
        product *= sorted[i].0;
    }

    return Ok(product);
}


fn part2(sorted: &Vec<(&i32, &i32)>) -> io::Result<i64> {
    
    let mut product: i64 = 1;
    for i in (sorted.len() - 3)..(sorted.len()) {
        product *= *sorted[i].0 as i64;
    }
    
    return Ok(product)
}


fn main() -> io::Result<()> {

    let frequencies = get_frequencies("src/fixtures/iday1.txt")?;

    let mut sorted: Vec<(&i32, &i32)> = frequencies.iter().collect();
    sorted.sort_unstable_by_key(|&(_, v)| Reverse(v));

    println!("{:?}", part1(&sorted)?);
    println!("{:?}", part2(&sorted)?);
    
    Ok(())
}

