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
        day!(4, day4, inputs);
        day!(5, day5, inputs);
        day!(6, day6, inputs);
        day!(7, day7, inputs);
        day!(8, day8, inputs);
        day!(9, day9, inputs);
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
    let forest = time!("day3#parse", { day3::Forest::from_str(input).unwrap() });

    let solution;
    time!("day3#1", {
        solution = forest.find_squares();
    });
    println!("Solution 1: {solution}");

    let solution;
    time!("day3#2", {
        solution = forest.find_rotated_squares();
    });
    println!("Solution 2: {solution}");
}

fn day4(input: &str) {
    let containers = time!("day4#parse", { day4::Containers::from_str(input).unwrap() });

    let solution;
    time!("day4#1", {
        solution = containers.find_required_instructions_to_repair();
    });
    println!("Solution 1: {solution}");

    let solution;
    time!("day4#2", {
        solution = containers.find_required_instructions_to_repair_merged_barcode();
    });
    println!("Solution 2: {solution}");
}

fn day5(input: &str) {
    let containers = time!("day5#parse", { day5::Microwave::from_str(input).unwrap() });

    let solution;
    time!("day5#1", {
        solution = containers.find_all_possible_numbers_recursively_summed(None, Some(3));
    });
    println!("Solution 1: {solution}");

    let solution;
    time!("day5#2", {
        solution = containers.find_all_possible_numbers_recursively_summed(Some(4), None);
    });
    println!("Solution 2: {solution}");

    let solution;
    time!("day5#2 optimized", {
        solution = containers.find_numbers_summed();
    });
    println!("Solution 2: {solution}");
}

fn day6(input: &str) {
    use day6::Coordinate;

    let lights = time!("day6#parse", { day6::LightGrid::from_str(input).unwrap() });

    let solution;
    time!("day6#1", {
        solution = lights.find_middle_node();
    });
    println!("Solution 1: {solution}");

    let solution;
    time!("day6#2", {
        solution = lights.untangle_and_find_coordinate(
            [
                Coordinate::new(47, 30),
                Coordinate::new(29, 59),
                Coordinate::new(56, 35),
            ],
            2026,
        )
    });
    println!("Solution 2: {solution}");
}

fn day7(input: &str) {
    let instructions = time!("day7#parse", {
        day7::InstructionMap::from_str(input).unwrap()
    });

    let solution;
    time!("day7#1", {
        solution = instructions.find_position_of_deterministic("SHOVEL");
    });
    println!("Solution 1: {solution}");

    // I had to get so much help for this solution that i wouldn't really count it as my own. It
    // works, and i got the start. But i only understood it after reading lots of reddit comments
    // and researching the problem via. AI. I had the "right idea", just not enough understanding to
    // fully execute it by myself.
    let solution;
    time!("day7#2", {
        solution = instructions.find_position_of_z3("X");
    });
    println!("Solution 2: {solution}");
}

fn day8(input: &str) {
    let wordpass = time!("day8#parse", { day8::WordPass::from_str(input).unwrap() });

    let solution;
    time!("day8#1", {
        solution = wordpass.find_password(0);
    });
    println!("Solution 1: {solution}");

    let solution;
    time!("day8#2", {
        solution = wordpass.find_password(100000000000000);
    });
    println!("Solution 2: {solution}");
}

fn day9(input: &str) {
    let board = time!("day9#parse", { day9::MainBoard::from_str(input).unwrap() });

    // Had to clone here, which obviously costs some time, because the solutions modify the boards
    // internally.
    //
    // Time is not present in the actual solution time though

    let mut new_board = board.clone();
    let solution;
    time!("day9#1", {
        new_board.solve_board_deterministic();
        solution = new_board.calculate_board_print_time();
    });
    println!("Solution 1: {solution}");

    let mut new_board = board.clone();
    let solution;
    time!("day9#2", {
        new_board.solve_board_recursively();
        solution = new_board.calculate_board_print_time();
    });

    println!("Solution 1: {solution}");
}
