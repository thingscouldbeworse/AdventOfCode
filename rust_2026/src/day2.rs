use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufReader, Read};


fn precal_distances() -> HashMap<(char, char), usize>{
    let colors: Vec<char> = "roygbv".chars().collect();
    let mut distances: HashMap<(char, char), usize> = HashMap::new();

    for x in 0..colors.len() {
        for y in 0..colors.len(){
            // distance between any two color beacons is count of chars
            // in between current and NEXT (never back)
            if y > x{
                distances.insert((colors[x], colors[y]), y - x); 
            }
            else {
                // longest is self-to-self, 6. Otherwise it's 6-|x-y|
                let dif = x - y;
                distances.insert((colors[x], colors[y]), 6 - dif);
            }
        }
    }

    return distances;
}


pub fn main() -> io::Result<()> {
    let distances = precal_distances();
    let mut distance_count = 0;
    let mut current: char = 'r';
    let mut previous: char = 'X';

    let file = File::open("src/fixtures/iday2.txt").unwrap();

    for byte in BufReader::new(file).bytes() {
        previous = current;
        let beacon = byte? as char;
        current = beacon;
        if previous != 'X' && current != 'X'{
            println!("{}, {}, {}", previous, current, distance_count);
            distance_count += distances[&(previous, current)];
        }
    }

    print!("{:}", distance_count);


    return Ok(());
}
