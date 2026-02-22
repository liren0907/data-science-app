#[path = "../../tests/common/mod.rs"]
mod common;

fn main() {
    let path = "data/test_integration.csv";
    println!("Generating mock CSV at {}...", path);
    common::csv_generator::generate_sample_csv(path).expect("Failed to generate mock CSV");
    println!("Done!");
}
