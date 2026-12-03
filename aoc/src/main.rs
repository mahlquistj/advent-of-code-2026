use std::str::FromStr;

mod macros;

fn main() {
    println!("Advent of Code 2026 solutions");
    let inputs = time!("Get inputs", { get_inputs!() });
    println!("----");

    time!("All", {
        day!(1, day1, inputs);
        day!(2, day2, inputs);
        day!(3, day3, inputs);
    })
}

fn day1(input: &str) {
    let inventory = time!("day1#parse", {
        day1::InventoryList::from_str(input).unwrap()
    });

    let solution;
    time!("day1#1", {
        solution = inventory.multiply_most_common();
    });
    println!("Solution 1: {solution}");

    let solution;
    time!("day1#2", {
        solution = inventory.multiply_least_common();
    });
    println!("Solution 2: {solution}");
}

fn day2(input: &str) {
    let program = time!("day2#parse", { day2::Program::from_str(input).unwrap() });

    let solution;
    time!("day2#1", {
        solution = program.find_distance_travelled();
    });
    println!("Solution 1: {solution}");

    let solution;
    time!("day2#2", {
        solution = program.find_max_distance_possible();
    });
    println!("Solution 2: {solution}");
}

fn day3(input: &str) {
    let program = time!("day3#parse", { day3::Forest::from_str(input).unwrap() });

    let solution;
    time!("day3#1", {
        solution = program.find_squares();
    });
    println!("Solution 1: {solution}");

    // let solution;
    // time!("day2#2", {
    //     solution = program.find_max_distance_possible();
    // });
    // println!("Solution 2: {solution}");
}
