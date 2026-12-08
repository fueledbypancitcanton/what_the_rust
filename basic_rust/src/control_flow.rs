#[allow(dead_code)] // silences warnings about unused code.
pub mod control_flow {
    pub fn test_if() {
        let age_to_drive = 16u8;

        println!("Enter the person's age: ");
        let myinput: &mut String = &mut String::from("");
        std::io::stdin().read_line(myinput).unwrap();

        let age = myinput.trim().parse::<u8>().unwrap();
        if age >= age_to_drive {
            println!("Issuing driver's license, because they are old enough");
        }
    }
}