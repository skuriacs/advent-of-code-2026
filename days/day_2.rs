use std::cmp;
use std::fs;
fn get_input(path: &str) -> Vec<String> {
    let text_input = fs::read_to_string(path).unwrap();
    let lines: Vec<String> = text_input.split("\r\n").map(String::from).collect();
    lines
}

fn get_distance(input: &str) -> usize {
    let roygbv = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut distance = 0;
    let mut cur_pos = 'r';
    for ch in input.chars().into_iter() {
        let cur_index = roygbv.iter().position(|x| *x == cur_pos).unwrap();
        let target_index = roygbv.iter().position(|x| *x == ch).unwrap();
        if cur_index < target_index {
            distance += target_index - cur_index;
        } else {
            distance += 6 - (cur_index - target_index);
        }
        cur_pos = ch;
    }
    return distance;
}

fn find_optimized_program(og_program: &str) -> usize {
    // THERE IS NO B IN MY INPUT
    let count = |target| og_program.chars().filter(|&c| c == target).count();

    //The minus one occurs when we do a jump fron two non-identical letters (I.E r -> v). That first 'v' will count as 5 distance, which matters in the * 6 below
    let r_count = count('r');
    let o_count = count('o') - 1;
    let y_count = count('y') - 1;
    let g_count = count('g') - 1;
    let v_count = count('v') - 1;

    // To jump from the farthest non-exact match, it would be 5 units.  So r->v would be 5 units, then all the vvvvvv's would be all 6 unit gaps,
    // then v ->b would be 5 units, but we have no b, so then it would be v->g which is just 4 units. so 19 of these unique gaps lengths exist if you keep
    // going down the pattern

    let distance = 19 + (r_count + o_count + y_count + g_count + v_count) * 6;
    distance
}
fn main() {
    let program = get_input("input.txt");

    let cleaned_input = program.get(0).unwrap();

    let distance = get_distance(cleaned_input);

    println!("Total distance traveled is {}", distance);

    let optimized_dist = find_optimized_program(cleaned_input);
    println!("Total optimized distance is {}", optimized_dist);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_distance() {
        assert_eq!(get_distance("obbvb"), 16);
        assert_eq!(get_distance("roygbv"), 11);
        assert_eq!(get_distance("vbgyor"), 30);
        assert_eq!(get_distance("vvvvvv"), 35);
    }

    #[test]
    fn test_optimized_program() {
        assert_eq!(find_optimized_program("rrrvvvgyyooo"), 67);
    }
}
