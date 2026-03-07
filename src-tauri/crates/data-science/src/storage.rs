use crate::analysis::infer_data_type;
use crate::parser::{read_csv_file, validate_csv_file};
use crate::types::*;
use crate::utils::{
    apply_search, apply_table_filters, apply_table_sorting, build_filter_operators, calculate_memory_usage,
    infer_value_type, value_to_string,
};
use chrono::Utc;
use std::collections::{HashMap, HashSet};
use std::path::Path;

lazy_static::lazy_static! {
    static ref CSV_DATA_STORE: std::sync::Mutex<HashMap<String, CSVDataStore>> = std::sync::Mutex::new(HashMap::new());
}

pub fn import_csv_to_store(file_path: &str) -> Result<TableLoadResult, String> {
    let csv_content = read_csv_file(file_path.to_string())?;
    let validation = validate_csv_file(file_path.to_string())?;
    let file_name = Path::new(file_path)
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("dataset.csv")
        .to_string();
    let file_id = format!("csv_{}", Utc::now().timestamp_millis());

    let (headers, rows, raw_data) = parse_csv_rows(
        file_path,
        &csv_content.content,
        &validation.delimiter,
        validation.has_headers,
        validation.column_count,
    )?;
    let schema = build_schema(&headers, &raw_data);
    let metadata = DataMetadata {
        row_count: rows.len(),
        column_count: headers.len(),
        file_size: csv_content.file_size as u64,
        encoding: csv_content.encoding,
        delimiter: validation.delimiter,
        has_headers: validation.has_headers,
        estimated_memory_usage: calculate_memory_usage(&rows),
    };

    let data_store = CSVDataStore {
        file_id: file_id.clone(),
        file_path: file_path.to_string(),
        file_name: file_name.clone(),
        headers: headers.clone(),
        raw_data,
        rows,
        schema: schema.clone(),
        metadata: metadata.clone(),
        created_at: Utc::now().to_rfc3339(),
        last_accessed: Utc::now().to_rfc3339(),
        last_query: None,
    };

    let preview_page = build_table_page(
        &data_store,
        &TableQuery {
            file_id: file_id.clone(),
            page: 1,
            page_size: 25,
            search: None,
            filters: Vec::new(),
            sort: None,
        },
    );

    let mut store = CSV_DATA_STORE
        .lock()
        .map_err(|error| format!("Failed to lock data store: {}", error))?;
    store.insert(file_id.clone(), data_store);

    Ok(TableLoadResult {
        file_id,
        file_path: file_path.to_string(),
        file_name,
        headers,
        metadata,
        schema,
        preview_page,
    })
}

pub fn get_table_page(query: &TableQuery) -> Result<TablePage, String> {
    let mut store = CSV_DATA_STORE
        .lock()
        .map_err(|error| format!("Failed to lock data store: {}", error))?;

    let data_store = store
        .get_mut(&query.file_id)
        .ok_or_else(|| format!("CSV file with ID '{}' not found", query.file_id))?;

    data_store.last_accessed = Utc::now().to_rfc3339();
    data_store.last_query = Some(query.clone());

    Ok(build_table_page(data_store, query))
}

pub fn get_table_schema(file_id: &str) -> Result<Vec<TableColumnSchema>, String> {
    let store = CSV_DATA_STORE
        .lock()
        .map_err(|error| format!("Failed to lock data store: {}", error))?;

    let data_store = store
        .get(file_id)
        .ok_or_else(|| format!("CSV file with ID '{}' not found", file_id))?;

    Ok(data_store.schema.clone())
}

pub fn update_table_cell(input: &UpdateTableCellInput) -> Result<TableRow, String> {
    let mut store = CSV_DATA_STORE
        .lock()
        .map_err(|error| format!("Failed to lock data store: {}", error))?;

    let data_store = store
        .get_mut(&input.file_id)
        .ok_or_else(|| format!("CSV file with ID '{}' not found", input.file_id))?;

    let schema = data_store
        .schema
        .iter()
        .find(|column| column.id == input.column)
        .cloned()
        .ok_or_else(|| format!("Column '{}' not found", input.column))?;

    let row = data_store
        .rows
        .iter_mut()
        .find(|row| row.row_id == input.row_id)
        .ok_or_else(|| format!("Row '{}' not found", input.row_id))?;

    row.values
        .insert(input.column.clone(), coerce_cell_value(&input.value, &schema.data_type));
    refresh_store(data_store);

    data_store
        .rows
        .iter()
        .find(|row| row.row_id == input.row_id)
        .cloned()
        .ok_or_else(|| format!("Row '{}' not found after update", input.row_id))
}

pub fn insert_table_row(input: &InsertTableRowInput) -> Result<TableRow, String> {
    let mut store = CSV_DATA_STORE
        .lock()
        .map_err(|error| format!("Failed to lock data store: {}", error))?;

    let data_store = store
        .get_mut(&input.file_id)
        .ok_or_else(|| format!("CSV file with ID '{}' not found", input.file_id))?;

    let mut values = HashMap::new();
    for column in &data_store.schema {
        let incoming = input
            .values
            .get(&column.id)
            .cloned()
            .unwrap_or(serde_json::Value::Null);
        values.insert(column.id.clone(), coerce_cell_value(&incoming, &column.data_type));
    }

    let row = TableRow {
        row_id: format!("row_{}", Utc::now().timestamp_micros()),
        values,
    };
    data_store.rows.push(row.clone());
    refresh_store(data_store);

    Ok(row)
}

pub fn delete_table_rows(input: &DeleteTableRowsInput) -> Result<usize, String> {
    let mut store = CSV_DATA_STORE
        .lock()
        .map_err(|error| format!("Failed to lock data store: {}", error))?;

    let data_store = store
        .get_mut(&input.file_id)
        .ok_or_else(|| format!("CSV file with ID '{}' not found", input.file_id))?;

    let row_ids: HashSet<&str> = input.row_ids.iter().map(String::as_str).collect();
    let before = data_store.rows.len();
    data_store.rows.retain(|row| !row_ids.contains(row.row_id.as_str()));
    let deleted = before.saturating_sub(data_store.rows.len());
    refresh_store(data_store);

    Ok(deleted)
}

pub fn export_table_csv(input: &ExportTableInput) -> Result<(), String> {
    let store = CSV_DATA_STORE
        .lock()
        .map_err(|error| format!("Failed to lock data store: {}", error))?;

    let data_store = store
        .get(&input.file_id)
        .ok_or_else(|| format!("CSV file with ID '{}' not found", input.file_id))?;

    let indices = if input.include_filters {
        let query = data_store.last_query.clone().unwrap_or(TableQuery {
            file_id: input.file_id.clone(),
            page: 1,
            page_size: data_store.rows.len().max(1),
            search: None,
            filters: Vec::new(),
            sort: None,
        });
        collect_indices(data_store, &query)
    } else {
        (0..data_store.rows.len()).collect()
    };

    let delimiter = data_store
        .metadata
        .delimiter
        .as_bytes()
        .first()
        .copied()
        .unwrap_or(b',');

    let mut writer = csv::WriterBuilder::new()
        .delimiter(delimiter)
        .from_path(&input.file_path)
        .map_err(|error| format!("Failed to create export file: {}", error))?;

    writer
        .write_record(&data_store.headers)
        .map_err(|error| format!("Failed to write export headers: {}", error))?;

    for index in indices {
        let row = &data_store.rows[index];
        let record: Vec<String> = data_store
            .headers
            .iter()
            .map(|header| row.values.get(header).map(value_to_string).unwrap_or_default())
            .collect();
        writer
            .write_record(&record)
            .map_err(|error| format!("Failed to write export row: {}", error))?;
    }

    writer.flush().map_err(|error| format!("Failed to flush export file: {}", error))?;
    Ok(())
}

// Backend-centric CSV data management functions
pub fn load_csv_into_store(file_path: &str) -> Result<CSVLoadResult, String> {
    let result = import_csv_to_store(file_path)?;
    Ok(CSVLoadResult {
        file_id: result.file_id,
        success: true,
        metadata: result.metadata,
        headers: result.headers,
        file_path: Some(result.file_path),
        file_name: Some(result.file_name),
        error_message: None,
    })
}

pub fn query_csv_data(query: &DataQuery) -> Result<DataPage, String> {
    let table_query = TableQuery {
        file_id: query.file_id.clone(),
        page: query.pagination.page,
        page_size: query.pagination.page_size,
        search: None,
        filters: query
            .filters
            .values()
            .map(|filter| TableFilter {
                column: filter.column.clone(),
                operator: filter.operator.clone(),
                value: Some(filter.value.clone()),
                secondary_value: None,
                case_sensitive: filter.case_sensitive,
            })
            .collect(),
        sort: query.sort.as_ref().map(|sort| TableSort {
            column: sort.column.clone(),
            direction: sort.direction.clone(),
            case_sensitive: sort.case_sensitive,
        }),
    };

    let page = get_table_page(&table_query)?;
    Ok(DataPage {
        data: page.rows.into_iter().map(|row| row.values).collect(),
        total_rows: page.total_rows,
        filtered_rows: page.filtered_rows,
        current_page: page.current_page,
        total_pages: page.total_pages,
        page_size: page.page_size,
        has_next: page.has_next,
        has_prev: page.has_prev,
    })
}

pub fn get_csv_headers(file_id: &str) -> Result<Vec<String>, String> {
    let store = CSV_DATA_STORE
        .lock()
        .map_err(|error| format!("Failed to lock data store: {}", error))?;

    let data_store = store
        .get(file_id)
        .ok_or_else(|| format!("CSV file with ID '{}' not found", file_id))?;

    Ok(data_store.headers.clone())
}

pub fn unload_csv_data(file_id: &str) -> Result<(), String> {
    let mut store = CSV_DATA_STORE
        .lock()
        .map_err(|error| format!("Failed to lock data store: {}", error))?;
    store.remove(file_id);
    Ok(())
}

fn parse_csv_rows(
    file_path: &str,
    content: &str,
    delimiter: &str,
    has_headers: bool,
    column_count: usize,
) -> Result<(Vec<String>, Vec<TableRow>, Vec<Vec<String>>), String> {
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(delimiter.as_bytes().first().copied().unwrap_or(b','))
        .has_headers(has_headers)
        .from_reader(content.as_bytes());

    let headers = if has_headers {
        reader
            .headers()
            .map_err(|error| format!("Failed to read CSV headers: {}", error))?
            .iter()
            .map(str::to_string)
            .collect::<Vec<_>>()
    } else {
        (0..column_count.max(1))
            .map(|index| format!("Column {}", index + 1))
            .collect::<Vec<_>>()
    };

    let raw_data = reader
        .records()
        .enumerate()
        .map(|(index, record)| {
            record
                .map(|row| row.iter().map(str::to_string).collect::<Vec<_>>())
                .map_err(|error| format!("Failed to parse CSV row {} in '{}': {}", index + 1, file_path, error))
        })
        .collect::<Result<Vec<_>, _>>()?;

    let schema = build_schema(&headers, &raw_data);
    let rows = raw_data
        .iter()
        .enumerate()
        .map(|(index, row)| TableRow {
            row_id: format!("row_{}", index + 1),
            values: headers
                .iter()
                .enumerate()
                .map(|(column_index, header)| {
                    let data_type = schema
                        .get(column_index)
                        .map(|column| column.data_type.as_str())
                        .unwrap_or("string");
                    let value = row
                        .get(column_index)
                        .map(|value| coerce_cell_text(value, data_type))
                        .unwrap_or(serde_json::Value::Null);
                    (header.clone(), value)
                })
                .collect(),
        })
        .collect();

    Ok((headers, rows, raw_data))
}

fn build_schema(headers: &[String], raw_data: &[Vec<String>]) -> Vec<TableColumnSchema> {
    headers
        .iter()
        .enumerate()
        .map(|(index, header)| {
            let values = raw_data
                .iter()
                .map(|row| row.get(index).cloned().unwrap_or_default())
                .collect::<Vec<_>>();
            let non_empty = values
                .iter()
                .filter(|value| !value.trim().is_empty())
                .cloned()
                .collect::<Vec<_>>();
            let data_type = infer_data_type(&non_empty);
            let null_count = values.iter().filter(|value| value.trim().is_empty()).count();
            let unique_count = values.iter().filter(|value| !value.trim().is_empty()).collect::<HashSet<_>>().len();
            let row_count = values.len().max(1);

            TableColumnSchema {
                id: header.clone(),
                name: header.clone(),
                data_type: if data_type == "unknown" { "string".to_string() } else { data_type.clone() },
                nullable: null_count > 0,
                unique_count,
                null_percentage: (null_count as f64 / row_count as f64) * 100.0,
                filter_operators: build_filter_operators(if data_type == "unknown" { "string" } else { &data_type }),
                sample_values: values
                    .iter()
                    .filter(|value| !value.trim().is_empty())
                    .take(5)
                    .cloned()
                    .collect(),
            }
        })
        .collect()
}

fn build_table_page(data_store: &CSVDataStore, query: &TableQuery) -> TablePage {
    let indices = collect_indices(data_store, query);
    let total_rows = data_store.rows.len();
    let filtered_rows = indices.len();
    let page_size = query.page_size.max(1);
    let total_pages = if filtered_rows == 0 {
        1
    } else {
        ((filtered_rows as f64) / (page_size as f64)).ceil() as usize
    };
    let current_page = query.page.max(1).min(total_pages.max(1));
    let start = (current_page - 1) * page_size;
    let end = usize::min(start + page_size, filtered_rows);
    let rows = if start >= filtered_rows {
        Vec::new()
    } else {
        indices[start..end]
            .iter()
            .map(|index| data_store.rows[*index].clone())
            .collect()
    };

    TablePage {
        rows,
        total_rows,
        filtered_rows,
        current_page,
        total_pages,
        page_size,
        has_next: current_page < total_pages,
        has_prev: current_page > 1,
    }
}

fn collect_indices(data_store: &CSVDataStore, query: &TableQuery) -> Vec<usize> {
    let search_indices = apply_search(&data_store.rows, query.search.as_deref());
    let filtered_indices = apply_table_filters(&data_store.rows, &search_indices, &query.filters);
    apply_table_sorting(&data_store.rows, &filtered_indices, query.sort.as_ref())
}

fn refresh_store(data_store: &mut CSVDataStore) {
    data_store.last_accessed = Utc::now().to_rfc3339();
    data_store.raw_data = data_store
        .rows
        .iter()
        .map(|row| {
            data_store
                .headers
                .iter()
                .map(|header| row.values.get(header).map(value_to_string).unwrap_or_default())
                .collect::<Vec<_>>()
        })
        .collect();
    data_store.schema = build_schema(&data_store.headers, &data_store.raw_data);
    data_store.metadata.row_count = data_store.rows.len();
    data_store.metadata.column_count = data_store.headers.len();
    data_store.metadata.estimated_memory_usage = calculate_memory_usage(&data_store.rows);

    if let Some(query) = data_store.last_query.clone() {
        let sort = query.sort.and_then(|sort| {
            if data_store.headers.iter().any(|header| header == &sort.column) {
                Some(sort)
            } else {
                None
            }
        });
        let filters = query
            .filters
            .into_iter()
            .filter(|filter| data_store.headers.iter().any(|header| header == &filter.column))
            .collect();
        data_store.last_query = Some(TableQuery { sort, filters, ..query });
    }
}

fn coerce_cell_text(value: &str, data_type: &str) -> serde_json::Value {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return serde_json::Value::Null;
    }

    match data_type {
        "number" => infer_value_type(trimmed),
        "boolean" => infer_value_type(trimmed),
        _ => serde_json::Value::String(trimmed.to_string()),
    }
}

fn coerce_cell_value(value: &serde_json::Value, data_type: &str) -> serde_json::Value {
    if value.is_null() {
        return serde_json::Value::Null;
    }

    match value {
        serde_json::Value::String(text) => coerce_cell_text(text, data_type),
        _ if data_type == "string" || data_type == "date" => serde_json::Value::String(value_to_string(value)),
        _ => infer_value_type(&value_to_string(value)),
    }
}
