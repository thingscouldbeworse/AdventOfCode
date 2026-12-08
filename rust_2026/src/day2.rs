use std::collections::HashMap;
use std::fs::File;
use std::fs;
use std::io::{self, BufReader, Read};


const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
const COLORS_MAX_DIST_ORD: [char; 5] = ['r', 'v', 'g', 'y', 'o'];

fn precal_distances() -> HashMap<(char, char), usize>{
    let mut distances: HashMap<(char, char), usize> = HashMap::new();

    for x in 0..COLORS.len() {
        for y in 0..COLORS.len(){
            // distance between any two color beacons is count of chars
            // in between current and NEXT (never back)
            if y > x{
                distances.insert((COLORS[x], COLORS[y]), y - x); 
            }
            else {
                // longest is self-to-self, 6. Otherwise it's 6-|x-y|
                let dif = x - y;
                distances.insert((COLORS[x], COLORS[y]), 6 - dif);
            }
        }
    }

    return distances;
}


pub fn part_one(filename: &str) -> io::Result<()> {
    let distances = precal_distances();
    let mut distance_count = 0;
    let mut current: char = 'r';
    let mut previous: char = 'X';

    let file = File::open(filename).unwrap();

    for byte in BufReader::new(file).bytes() {
        previous = current;
        let beacon = byte? as char;
        current = beacon;
        if previous != 'X' && current != 'X' {
            println!("{}, {}, {}", previous, current, distance_count);
            distance_count += distances[&(previous, current)];
        }
    }

    print!("{:}", distance_count);


    return Ok(());
}


pub fn part_two() -> io::Result<()> {
    // let's just write a new file rearranged and 
    // hand it off to part_one()
    let filename = "src/fixtures/iday2.txt";
    let file: File = File::open(filename).unwrap();

    let mut frequencies: HashMap<char, i32> = HashMap::new();

    for byte in BufReader::new(file).bytes() {
        let beacon: char = byte? as char;
        let beacon_freq: &mut i32 = frequencies.entry(beacon).or_default();
        *beacon_freq += 1; 
    }

    let mut new_string = String::new();
    for beacon in COLORS_MAX_DIST_ORD {
        if frequencies.contains_key(&beacon) {
            new_string.extend(std::iter::repeat_n(
                beacon, frequencies[&beacon] as usize));
        }
    }

    println!("{}", new_string);
    fs::write("src/fixtures/p2.txt", new_string)?;
    let final_res = part_one("src/fixtures/p2.txt");

    return Ok(())

}


pub fn main() {
    part_two();
}
