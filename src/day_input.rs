#[derive(Debug)]
pub(crate) enum InputType {
    Real,
    #[allow(dead_code)]
    Example,
}

pub(crate) fn get_input(stage: &str, input_type: InputType) -> String {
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
