pub mod day1;
pub mod day2;
pub mod day3;
pub mod day4;
pub mod day5;
pub mod day6;
pub mod day7;
pub mod day8;

pub fn get_solver(day: u8) -> Option<fn(&str)> {
    match day {
        1 => Some(crate::days::day1::solve),
        2 => Some(crate::days::day2::solve),
        3 => Some(crate::days::day3::solve),
        4 => Some(crate::days::day4::solve),
        5 => Some(crate::days::day5::solve),
        6 => Some(crate::days::day6::solve),
        7 => Some(crate::days::day7::solve),
        8 => Some(crate::days::day8::solve),
        _ => None,
    }
}
