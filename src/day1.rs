use std::{fs::OpenOptions, io::Read};

use itertools::Itertools;

pub fn part1() {
    let Ok(mut fs) = OpenOptions::new()
        .read(true)
        .write(false)
        .create(false)
        .create_new(false)
        .open("data/day1.txt")
    else {
        panic!("cannot find day1 data file!");
    };

    let mut ids = "".to_string();
    let _bytes_read = fs
        .read_to_string(&mut ids)
        .expect("Cannot read IDs from file!");

    let ids: Vec<u16> = ids
        .split_whitespace()
        .filter(|s| s.len() > 0)
        .filter_map(|s| u16::from_str_radix(s, 10).ok())
        .collect_vec();

    let counts = ids.into_iter().counts();
    let k_largest = counts
        .into_iter()
        .k_largest_by(3, |(_k1, v1), (_k2, v2)| v1.cmp(v2))
        .map(|(k, _v)| k as usize)
        .collect_vec();

    let product = k_largest.iter().product::<usize>();
    println!(
        "The 3 largest IDs are {:?} and their product is {product}",
        k_largest
    );
}

pub fn part2() {
    let mut file = OpenOptions::new()
        .read(true)
        .write(false)
        .create(false)
        .create_new(false)
        .open("data/day1.txt")
        .expect("Could not open day1 data file!");

    let mut ids = "".to_string();
    let _bytes_read = file
        .read_to_string(&mut ids)
        .expect("Cannot read IDs from file!");

    let ids: Vec<u16> = ids
        .split_whitespace()
        .filter(|s| s.len() > 0)
        .filter_map(|s| u16::from_str_radix(s, 10).ok())
        .collect_vec();

    let counts = ids.into_iter().counts();
    let k_smallest = counts
        .into_iter()
        .k_smallest_by(3, |(_k1, v1), (_k2, v2)| v1.cmp(v2))
        .map(|(k, _v)| k as usize)
        .collect_vec();

    let product = k_smallest.iter().product::<usize>();
    println!(
        "The 3 least IDs are {:?} and their product is {product}",
        k_smallest
    );
}
