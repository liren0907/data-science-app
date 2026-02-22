mod common;
use data_science_app_core::data_science;

#[tokio::test]
async fn test_read_csv_file_command() {
    let test_file = "data/test_integration.csv";
    common::csv_generator::generate_sample_csv(test_file).expect("Failed to generate test CSV");

    // Call the command wrapper directly
    let result = data_science::read_csv_file(test_file.to_string()).await;

    assert!(result.is_ok());
    let content = result.unwrap();

    // Check header presence in raw content
    assert!(content.content.contains("Timestamp,Category,Value,Accuracy,Status"));
    // We generated 100 rows
    assert_eq!(content.estimated_rows, 100);

    // Clean up
    let _ = std::fs::remove_file(test_file);
}

#[tokio::test]
async fn test_analyze_csv_columns_command() {
    let test_file = "test_analysis.csv";
    common::csv_generator::generate_sample_csv(test_file).expect("Failed to generate test CSV");

    let result = data_science::analyze_csv_columns(test_file.to_string()).await;

    assert!(result.is_ok());
    let analysis = result.unwrap();
    // Header has 5 columns
    assert_eq!(analysis.len(), 5);

    // Check if Value was inferred as number
    let value_analysis = analysis.iter().find(|c| c.name == "Value").unwrap();
    assert_eq!(value_analysis.data_type, "number");

    let _ = std::fs::remove_file(test_file);
}
