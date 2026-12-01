pub mod day1;

pub fn get_solver(day: u8) -> Option<fn(&str)> {
    match day {
        1 => Some(crate::days::day1::solve),
        _ => None,
    }
}
