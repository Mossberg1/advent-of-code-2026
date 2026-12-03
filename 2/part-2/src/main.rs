use std::{collections::HashMap, fs::File, io::Read};

fn main() {
    let mut file = File::open("../input.txt").expect("Could not open file!");

    let mut content = String::new();
    file.read_to_string(&mut content).expect("Could not read file content!");

    let mut program: Vec<char> = content.chars().collect();
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut new_program: Vec<char> = Vec::new();

    let mut current_pos = 0;

    while !program.is_empty() {
        let mut map: HashMap<char, usize> = HashMap::new();
        
        for ch in &program {
            let mut i = current_pos + 1;
            while waypoints[i % 6] != *ch {
                i += 1;
            }
            map.insert(*ch, i - current_pos);
        }

        let (key, val) = map.iter().max_by_key(|&(_, &v)| v).unwrap();
        current_pos += val;
        new_program.push(*key);
        program.remove(program.iter().position(|&x| x == *key).unwrap());
    }

    println!("{current_pos}");
}

