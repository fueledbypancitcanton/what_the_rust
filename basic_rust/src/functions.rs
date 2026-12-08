#[allow(dead_code)] // silences warnings about unused code.
// nested modules
pub mod helpers {
    pub fn get_full_name(first: &str, last: &str) -> String {
        let full_name = format!("{0} {1}", first, last);
        return full_name;
    }
}

#[allow(dead_code)] // silences warnings about unused code.
// nested modules
pub mod another_module {
    pub fn add_age_5(age: u32) -> u32 {
        return age + 5;
    }
}