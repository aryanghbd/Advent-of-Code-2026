use std::collections::HashMap;
use std::io;

// This gives me the positions


fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input);

    let program = input.trim();
    
    let characterMap = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5)
    ]);
    
    let mut pos : i32 = 0;
    let mut total : i32 = 0;
    for c in program.chars() {
        let target = *characterMap.get(&c).expect("Not a valid waypoint");
        
        // println!("{}", target);
        
        // given the target and where i'm at rn 
        // getting from o to o for example is going to be 5 - 5 = 0 + 6, since im moving to the next
        // cycle
        // when target == pos we need to finesse it
        let distance : i32 = (target - pos - 1).rem_euclid(6) + 1; 
        total += distance;
        pos = target;
    }

    println!("{}", total);
    
    // for part 2 it just makes sense to greedily pick the same letters, then the one prior, and so
    // on until we exhaust them. 
    let mut counts: HashMap<char, usize> = HashMap::new();
    for c in program.chars() {
        *counts.entry(c).or_insert(0) += 1;
    }

    let mut pos2: i32 = 0;
    let mut total2: i32 = 0;

    while counts.values().any(|&count| count > 0) {
        let mut best_dist: i32 = 0;
        let mut best_target: i32 = 0;
        let mut best_char: char = 'r';

        for (&c, &target) in &characterMap {
            if counts.get(&c).copied().unwrap_or(0) == 0 {
                continue;
            }
            let distance: i32 = (target - pos2 - 1).rem_euclid(6) + 1;
            if distance > best_dist {
                best_dist = distance;
                best_target = target;
                best_char = c;
            }
        }

        total2 += best_dist;
        pos2 = best_target;
        *counts.get_mut(&best_char).unwrap() -= 1;
    }

    println!("{}", total2);
}
