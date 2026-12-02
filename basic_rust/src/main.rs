pub mod variables_and_types;
pub mod console_input;
pub mod functions;
fn main() {
    variables_and_types::run();
    console_input::run();

    // call get_full_name function
    let myresult = functions::get_full_name("Jules", "Tabuno");
    println!("{}", myresult);
}
