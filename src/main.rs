use std::collections::HashMap;

fn main() {
    day_1(SortDirection::LeastCommon);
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
    raw_input
}
