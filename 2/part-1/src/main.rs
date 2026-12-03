use std::{fs::File, io::Read};

fn main() {
    let mut file = File::open("../input.txt").expect("Could not open file!");

    let mut content = String::new();
    file.read_to_string(&mut content).expect("Could not read file content!");

    let program: Vec<char> = content.chars().collect();
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut total = 0;

    for ch in program {
        loop {
            let waypoint = waypoints[(total + 1) % 6];
            if waypoint == ch {
                break;
            }
            total += 1;
        }
        total += 1;
    }

    println!("Total: {total}");
}
