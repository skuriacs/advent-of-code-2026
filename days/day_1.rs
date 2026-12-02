use std::collections::HashMap;
use std::fs;

fn get_input(path: &str) -> Vec<String> {
    let text_input = fs::read_to_string(path).unwrap();
    let lines: Vec<String> = text_input.split("\n").map(String::from).collect();
    lines
}

fn create_id_map(lines: &Vec<String>) -> HashMap<u32, u32> {
    let mut id_map: HashMap<u32, u32> = HashMap::new();
    for line in lines {
        if let Ok(u32_line) = line.trim().parse::<u32>() {
            let id_counter = id_map
                .entry(u32_line)
                .and_modify(|counter| *counter += 1)
                .or_insert(1);
        }
    }
    id_map
}
fn main() {
    let lines = get_input("input.txt");
    let id_map = create_id_map(&lines);

    // Part 1
    let mut sorted_id_counters: Vec<(&u32, &u32)> = id_map.iter().collect();
    sorted_id_counters.sort_by(|a, b| b.1.cmp(a.1));

    let top_3 = &sorted_id_counters[..3];

    let max_score = top_3[0].0 * top_3[1].0 * top_3[2].0;
    println!("Most Common ID Score = {}", max_score);

    // Part 2
    sorted_id_counters.sort_by(|a, b| a.1.cmp(b.1));

    let min_3 = &sorted_id_counters[..3];

    let min_score = min_3[0].0 * min_3[1].0 * min_3[2].0;
    println!("Least Common ID Score = {}", min_score);
}
