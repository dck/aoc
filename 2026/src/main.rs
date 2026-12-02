use aoc2026::{self, days};

fn main() {
    if  std::env::args().len() < 2 {
        eprintln!("Usage: <day> <input_file|->");
        std::process::exit(1);
    }

    let day: u8 = std::env::args().nth(1).unwrap().parse().expect("Invalid day");
    let filename = std::env::args().nth(2).unwrap_or("-".to_string());
    let input = match aoc2026::read_input(&filename) {
        Ok(content) => content.trim().to_string(),
        Err(err) => {
            eprintln!("Error reading input: {}", err);
            std::process::exit(1);
        }
    };

    if let Some(solver) = days::get_solver(day) {
        solver(&input);
    } else {
        eprintln!("No solver for day {}", day);
        std::process::exit(1);
    }
}
