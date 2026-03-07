mod common;
use data_science_app_core::data_science;
use data_science::{
    delete_table_rows, export_table_csv, get_table_page, get_table_schema, import_csv_to_store, insert_table_row,
    update_table_cell, DeleteTableRowsInput, ExportTableInput, InsertTableRowInput, TableQuery, UpdateTableCellInput,
};
use std::collections::HashMap;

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

#[test]
fn test_table_workspace_flow() {
    let test_file = "test_table_workspace.csv";
    let export_file = "test_table_workspace_export.csv";
    common::csv_generator::generate_sample_csv(test_file).expect("Failed to generate test CSV");

    let load_result = import_csv_to_store(test_file.to_string()).expect("Failed to import CSV");
    assert_eq!(load_result.preview_page.current_page, 1);
    assert_eq!(load_result.metadata.row_count, 100);

    let schema = get_table_schema(load_result.file_id.clone()).expect("Failed to fetch schema");
    assert_eq!(schema.len(), 5);

    let first_page = get_table_page(TableQuery {
        file_id: load_result.file_id.clone(),
        page: 1,
        page_size: 10,
        search: Some("Sensors".to_string()),
        filters: Vec::new(),
        sort: None,
    })
    .expect("Failed to query table page");
    assert!(first_page.filtered_rows > 0);
    assert!(first_page.rows.iter().all(|row| {
        row.values
            .get("Category")
            .map(|value| value.to_string().contains("Sensors"))
            .unwrap_or(false)
    }));

    let first_row_id = load_result.preview_page.rows[0].row_id.clone();
    update_table_cell(UpdateTableCellInput {
        file_id: load_result.file_id.clone(),
        row_id: first_row_id.clone(),
        column: "Category".to_string(),
        value: serde_json::Value::String("Edited".to_string()),
    })
    .expect("Failed to update cell");

    let updated_page = get_table_page(TableQuery {
        file_id: load_result.file_id.clone(),
        page: 1,
        page_size: 5,
        search: Some("Edited".to_string()),
        filters: Vec::new(),
        sort: None,
    })
    .expect("Failed to query edited row");
    assert_eq!(updated_page.filtered_rows, 1);

    let mut insert_values = HashMap::new();
    insert_values.insert("Timestamp".to_string(), serde_json::json!(999999));
    insert_values.insert("Category".to_string(), serde_json::json!("Inserted"));
    insert_values.insert("Value".to_string(), serde_json::json!(42.5));
    insert_values.insert("Accuracy".to_string(), serde_json::json!(0.99));
    insert_values.insert("Status".to_string(), serde_json::json!("Success"));
    let inserted_row = insert_table_row(InsertTableRowInput {
        file_id: load_result.file_id.clone(),
        values: insert_values,
    })
    .expect("Failed to insert row");

    let inserted_page = get_table_page(TableQuery {
        file_id: load_result.file_id.clone(),
        page: 1,
        page_size: 5,
        search: Some("Inserted".to_string()),
        filters: Vec::new(),
        sort: None,
    })
    .expect("Failed to query inserted row");
    assert_eq!(inserted_page.filtered_rows, 1);

    let deleted = delete_table_rows(DeleteTableRowsInput {
        file_id: load_result.file_id.clone(),
        row_ids: vec![inserted_row.row_id],
    })
    .expect("Failed to delete row");
    assert_eq!(deleted, 1);

    export_table_csv(ExportTableInput {
        file_id: load_result.file_id,
        file_path: export_file.to_string(),
        include_filters: false,
    })
    .expect("Failed to export edited CSV");

    let export_content = std::fs::read_to_string(export_file).expect("Failed to read export file");
    assert!(export_content.contains("Edited"));

    let _ = std::fs::remove_file(test_file);
    let _ = std::fs::remove_file(export_file);
}
