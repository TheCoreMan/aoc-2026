use std::collections::HashMap;

fn main() {
    // day_1(SortDirection::LeastCommon);
    day_2();
}

enum SortDirection {
    MostCommon,
    LeastCommon,
}

fn day_1(sort_direction: SortDirection) {
    let raw_input = get_input("1", InputType::Real);

    let ids: Vec<u32> = raw_input
        .split('\n')
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().unwrap())
        .collect();

    let mut ids_to_counter: HashMap<u32, u32> = HashMap::new();
    for id in ids {
        *ids_to_counter.entry(id).or_insert(0) += 1;
    }

    let mut kv_pairs: Vec<_> = ids_to_counter.iter().collect();
    match sort_direction {
        SortDirection::MostCommon => {
            kv_pairs.sort_by(|lhs, rhs| rhs.1.cmp(lhs.1));
        }
        SortDirection::LeastCommon => {
            kv_pairs.sort_by(|lhs, rhs| lhs.1.cmp(rhs.1));
        }
    }

    let top_3_product = kv_pairs
        .into_iter()
        .take(3)
        .fold(1, |acc, elem| acc * elem.0);
    println!("result: {}", top_3_product);
}

#[derive(Debug)]
enum InputType {
    Real,
    Example,
}

fn get_input(stage: &str, input_type: InputType) -> String {
    let filename = format!("{}.{:?}.txt", stage, input_type);
    let input_file_buf = std::path::Path::new("inputs").join(filename);
    let input_file_path = input_file_buf.as_path();
    let raw_input = match std::fs::read_to_string(input_file_path) {
        Err(err) => {
            eprintln!(
                "Couldn't read input file {:?}. Err: {}",
                input_file_path, err
            );
            std::process::exit(1);
        }
        Ok(content) => content,
    };
    let trimmed = raw_input.trim_end();
    trimmed.to_string()
}

fn day_2() {
    let input = get_input("2", InputType::Real);
    // second part
    let rearranged_plan = day_2_rearrange_plan(input.as_str());
    println!("result: {}", day_2_impl(rearranged_plan.as_str()));
}

fn day_2_impl(program: &str) -> usize {
    let mut head = 'r';
    let total_walked = program
        .chars()
        .map(|c| {
            let (first, second, distance) = get_distance(head, c);
            println!("roygbvroygbv");
            let firstgap = (0..first).map(|_| "-").collect::<String>();
            let secondgap = (first..second - 1).map(|_| "-").collect::<String>();
            println!(
                "{}^{}c robot travels distance {}",
                firstgap, secondgap, distance
            );
            head = c;
            distance
        })
        .sum();
    total_walked
}

fn get_distance(head: char, c: char) -> (usize, usize, usize) {
    let pattern_twice = "roygbvroygbv";
    let first = pattern_twice.find(head).unwrap();
    let second_close = pattern_twice.find(c).unwrap();
    let second_far = pattern_twice.rfind(c).unwrap();
    let mut second = second_close;
    if second_close <= first {
        second = second_far
    }
    let distance = second - first;
    (first, second, distance)
}

fn day_2_rearrange_plan(plan: &str) -> String {
    let mut plan_as_vec = plan.chars().collect::<Vec<char>>();
    plan_as_vec.sort_by(|rhs, lhs| {
        // since the robot starts at red, r plus reversed original pattern
        let pattern = "roygbvroygbv";
        let order = format!("r{}", pattern.chars().rev().collect::<String>());
        order.find(*rhs).cmp(&order.find(*lhs))
    });
    let new_plan = plan_as_vec.iter().cloned().collect::<String>();
    println!("old plan: {}, new plan: {}", plan, new_plan);
    new_plan
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_2_rearrange() {
        assert_eq!("rvvvbg", day_2_rearrange_plan("vrvbvg"));
        assert_eq!("rvgyyyoooo", day_2_rearrange_plan("groovyyoyo"));
    }

    #[test]
    fn test_rearranged_plans() {
        assert_eq!(55, day_2_impl(day_2_rearrange_plan("groovyyoyo").as_str()));
        assert_eq!(
            103,
            day_2_impl(day_2_rearrange_plan("roygbvroygbvroygbv").as_str())
        );
    }

    #[test]
    fn test_day_2_impl() {
        let cases: Vec<(&str, usize)> = vec![
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ];
        for case in cases {
            let result = day_2_impl(case.0);
            assert_eq!(case.1, result, "testing {}", case.0);
        }
    }
}
