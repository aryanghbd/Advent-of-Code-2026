use std::io;
use std::collections::HashMap;

fn main() {

    // hashmap to find most frequent elements
    let mut idFrequency = HashMap::new();
    
    for line in io::stdin().lines() {
        let line = line.expect("Failed to read line");
        let current : i32 = line.parse().unwrap();
        let freq = idFrequency.entry(current).or_insert(0);
        *freq += 1;
    }
    
    //very ratchet
    let ans: i32 = {
        let mut v: Vec<_> = idFrequency.iter().collect();
        v.sort_unstable_by_key(|&(_, count)| count); // for least freq but for most freq just replace with Cmp::Reverse
        v.into_iter()
            .take(3)
            .map(|(&id, &count)| id) 
            .product()
    };
    
    println!("Answer is {}", ans);
    
}