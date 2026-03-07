use crate::types::{FilterSpec, SortSpec, TableColumnSchema, TableFilter, TableRow, TableSort};
use std::collections::HashMap;

pub fn infer_data_types(raw_data: &[Vec<String>], headers: &[String]) -> Vec<HashMap<String, serde_json::Value>> {
    raw_data
        .iter()
        .map(|row| {
            let mut processed_row = HashMap::new();
            for (i, value) in row.iter().enumerate() {
                if let Some(header) = headers.get(i) {
                    processed_row.insert(header.clone(), infer_value_type(value));
                }
            }
            processed_row
        })
        .collect()
}

pub fn infer_value_type(value: &str) -> serde_json::Value {
    let trimmed = value.trim();

    if trimmed.is_empty() {
        return serde_json::Value::Null;
    }

    if let Ok(int_val) = trimmed.parse::<i64>() {
        return serde_json::Value::Number(serde_json::Number::from(int_val));
    }

    if let Ok(float_val) = trimmed.parse::<f64>() {
        if let Some(num) = serde_json::Number::from_f64(float_val) {
            return serde_json::Value::Number(num);
        }
    }

    match trimmed.to_lowercase().as_str() {
        "true" => return serde_json::Value::Bool(true),
        "false" => return serde_json::Value::Bool(false),
        _ => {}
    }

    serde_json::Value::String(trimmed.to_string())
}

pub fn build_filter_operators(data_type: &str) -> Vec<String> {
    match data_type {
        "number" => vec!["equals", "min", "max", "between"],
        "boolean" => vec!["equals"],
        "date" => vec!["equals", "from", "to", "between"],
        _ => vec!["contains", "equals"],
    }
    .into_iter()
    .map(str::to_string)
    .collect()
}

pub fn coerce_value_by_type(value: &serde_json::Value, schema: &TableColumnSchema) -> serde_json::Value {
    if value.is_null() {
        return serde_json::Value::Null;
    }

    match schema.data_type.as_str() {
        "number" => coerce_number(value).unwrap_or_else(|| serde_json::Value::Null),
        "boolean" => coerce_boolean(value)
            .map(serde_json::Value::Bool)
            .unwrap_or(serde_json::Value::Null),
        "date" => serde_json::Value::String(value_to_string(value).trim().to_string()),
        _ => serde_json::Value::String(value_to_string(value)),
    }
}

pub fn value_to_string(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::Null => String::new(),
        serde_json::Value::Bool(v) => v.to_string(),
        serde_json::Value::Number(v) => v.to_string(),
        serde_json::Value::String(v) => v.clone(),
        _ => value.to_string(),
    }
}

pub fn apply_search(rows: &[TableRow], query: Option<&str>) -> Vec<usize> {
    let search = query.unwrap_or("").trim().to_lowercase();
    if search.is_empty() {
        return (0..rows.len()).collect();
    }

    rows.iter()
        .enumerate()
        .filter_map(|(index, row)| {
            let matches = row
                .values
                .values()
                .any(|value| value_to_string(value).to_lowercase().contains(&search));
            if matches { Some(index) } else { None }
        })
        .collect()
}

pub fn apply_table_filters(rows: &[TableRow], indices: &[usize], filters: &[TableFilter]) -> Vec<usize> {
    if filters.is_empty() {
        return indices.to_vec();
    }

    indices
        .iter()
        .copied()
        .filter(|index| {
            filters.iter().all(|filter| {
                rows[*index]
                    .values
                    .get(&filter.column)
                    .map(|value| match_table_filter(value, filter))
                    .unwrap_or(false)
            })
        })
        .collect()
}

pub fn apply_table_sorting(rows: &[TableRow], indices: &[usize], sort: Option<&TableSort>) -> Vec<usize> {
    let Some(sort_spec) = sort else {
        return indices.to_vec();
    };

    let mut sorted_indices = indices.to_vec();
    sorted_indices.sort_by(|a, b| {
        let value_a = rows[*a].values.get(&sort_spec.column);
        let value_b = rows[*b].values.get(&sort_spec.column);

        match (value_a, value_b) {
            (Some(left), Some(right)) => compare_values(left, right, &sort_spec.direction, sort_spec.case_sensitive),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => std::cmp::Ordering::Equal,
        }
    });

    sorted_indices
}

pub fn apply_filters(data: &[HashMap<String, serde_json::Value>], filters: &HashMap<String, FilterSpec>) -> Vec<usize> {
    if filters.is_empty() {
        return (0..data.len()).collect();
    }

    data.iter()
        .enumerate()
        .filter_map(|(index, row)| {
            let matches_all = filters.iter().all(|(_, filter)| {
                row.get(&filter.column)
                    .map(|value| match_legacy_filter(value, &filter.operator, &filter.value, filter.case_sensitive))
                    .unwrap_or(false)
            });
            if matches_all { Some(index) } else { None }
        })
        .collect()
}

pub fn apply_sorting(
    indices: &[usize],
    data: &[HashMap<String, serde_json::Value>],
    sort_spec: &SortSpec,
) -> Vec<usize> {
    let mut sorted_indices = indices.to_vec();
    sorted_indices.sort_by(|a, b| {
        let value_a = data[*a].get(&sort_spec.column);
        let value_b = data[*b].get(&sort_spec.column);

        match (value_a, value_b) {
            (Some(left), Some(right)) => compare_values(left, right, &sort_spec.direction, sort_spec.case_sensitive),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => std::cmp::Ordering::Equal,
        }
    });
    sorted_indices
}

pub fn compare_values(
    a: &serde_json::Value,
    b: &serde_json::Value,
    direction: &str,
    case_sensitive: bool,
) -> std::cmp::Ordering {
    let ordering = match (a, b) {
        (serde_json::Value::Number(n1), serde_json::Value::Number(n2)) => {
            let f1 = n1.as_f64().unwrap_or(0.0);
            let f2 = n2.as_f64().unwrap_or(0.0);
            f1.partial_cmp(&f2).unwrap_or(std::cmp::Ordering::Equal)
        }
        (serde_json::Value::Bool(b1), serde_json::Value::Bool(b2)) => b1.cmp(b2),
        _ => {
            let left = value_to_string(a);
            let right = value_to_string(b);
            if case_sensitive {
                left.cmp(&right)
            } else {
                left.to_lowercase().cmp(&right.to_lowercase())
            }
        }
    };

    if direction == "desc" {
        ordering.reverse()
    } else {
        ordering
    }
}

pub fn calculate_memory_usage(data: &[TableRow]) -> usize {
    data.len() * std::mem::size_of::<TableRow>()
}

pub fn detect_encoding(bytes: &[u8]) -> String {
    let mut detector = chardetng::EncodingDetector::new();
    detector.feed(bytes, true);
    let encoding = detector.guess(None, true);

    match encoding.name() {
        "UTF-8" => "UTF-8".to_string(),
        "UTF-16LE" => "UTF-16LE".to_string(),
        "UTF-16BE" => "UTF-16BE".to_string(),
        "windows-1252" => "Windows-1252".to_string(),
        "ISO-8859-1" => "ISO-8859-1".to_string(),
        _ => "UTF-8".to_string(),
    }
}

pub fn generate_sample_csv_file(path: &str) -> std::io::Result<()> {
    use std::fs::File;
    use std::io::{BufWriter, Write};

    let file = File::create(path)?;
    let mut writer = BufWriter::new(file);

    writeln!(writer, "Timestamp,Category,Value,Accuracy,Status")?;

    let categories = ["Sensors", "Network", "Storage", "Compute", "Security"];
    let statuses = ["Success", "Warning", "Error", "Pending"];

    for i in 0..100 {
        let timestamp = 1700000000 + (i * 60);
        let category = categories[i % categories.len()];
        let value = (i as f64 * 1.5 + 10.0) % 100.0;
        let accuracy = 0.85 + (i as f64 * 0.001) % 0.15;
        let status = statuses[i % statuses.len()];

        writeln!(
            writer,
            "{},{},{:.2},{:.4},{}",
            timestamp, category, value, accuracy, status
        )?;
    }

    writer.flush()?;
    Ok(())
}

fn match_table_filter(value: &serde_json::Value, filter: &TableFilter) -> bool {
    match filter.operator.as_str() {
        "contains" => {
            let value_text = normalize_case(value_to_string(value), filter.case_sensitive);
            let filter_text = normalize_case(
                filter
                    .value
                    .as_ref()
                    .map(value_to_string)
                    .unwrap_or_default(),
                filter.case_sensitive,
            );
            value_text.contains(&filter_text)
        }
        "equals" => match (value, filter.value.as_ref()) {
            (serde_json::Value::Bool(left), Some(right)) => coerce_boolean(right).map(|v| v == *left).unwrap_or(false),
            (serde_json::Value::Number(left), Some(right)) => {
                coerce_number(right)
                    .and_then(|v| v.as_f64())
                    .map(|v| left.as_f64().unwrap_or(0.0) == v)
                    .unwrap_or(false)
            }
            (_, Some(right)) => {
                normalize_case(value_to_string(value), filter.case_sensitive)
                    == normalize_case(value_to_string(right), filter.case_sensitive)
            }
            _ => false,
        },
        "min" | "from" => compare_numeric_or_text(value, filter.value.as_ref(), |left, right| left >= right),
        "max" | "to" => compare_numeric_or_text(value, filter.value.as_ref(), |left, right| left <= right),
        "between" => {
            let Some(first) = filter.value.as_ref() else {
                return false;
            };
            let Some(second) = filter.secondary_value.as_ref() else {
                return false;
            };

            if let (Some(left), Some(start), Some(end)) = (
                numeric_value(value),
                numeric_value(first),
                numeric_value(second),
            ) {
                left >= start && left <= end
            } else {
                let left = value_to_string(value);
                let start = value_to_string(first);
                let end = value_to_string(second);
                left >= start && left <= end
            }
        }
        _ => false,
    }
}

fn match_legacy_filter(
    value: &serde_json::Value,
    operator: &str,
    filter_value: &serde_json::Value,
    case_sensitive: bool,
) -> bool {
    let filter = TableFilter {
        column: String::new(),
        operator: operator.to_string(),
        value: Some(filter_value.clone()),
        secondary_value: None,
        case_sensitive,
    };
    match_table_filter(value, &filter)
}

fn normalize_case(value: String, case_sensitive: bool) -> String {
    if case_sensitive {
        value
    } else {
        value.to_lowercase()
    }
}

fn compare_numeric_or_text<F>(value: &serde_json::Value, filter: Option<&serde_json::Value>, compare: F) -> bool
where
    F: Fn(f64, f64) -> bool,
{
    let Some(filter_value) = filter else {
        return false;
    };

    if let (Some(left), Some(right)) = (numeric_value(value), numeric_value(filter_value)) {
        compare(left, right)
    } else {
        let left = value_to_string(value);
        let right = value_to_string(filter_value);
        compare_text(&left, &right, compare)
    }
}

fn compare_text<F>(left: &str, right: &str, compare: F) -> bool
where
    F: Fn(f64, f64) -> bool,
{
    match left.cmp(right) {
        std::cmp::Ordering::Less => compare(-1.0, 0.0),
        std::cmp::Ordering::Equal => compare(0.0, 0.0),
        std::cmp::Ordering::Greater => compare(1.0, 0.0),
    }
}

fn numeric_value(value: &serde_json::Value) -> Option<f64> {
    match value {
        serde_json::Value::Number(number) => number.as_f64(),
        serde_json::Value::String(text) => text.trim().parse::<f64>().ok(),
        _ => None,
    }
}

fn coerce_number(value: &serde_json::Value) -> Option<serde_json::Value> {
    match value {
        serde_json::Value::Number(number) => Some(serde_json::Value::Number(number.clone())),
        serde_json::Value::String(text) => {
            if let Ok(int_value) = text.trim().parse::<i64>() {
                Some(serde_json::Value::Number(serde_json::Number::from(int_value)))
            } else if let Ok(float_value) = text.trim().parse::<f64>() {
                serde_json::Number::from_f64(float_value).map(serde_json::Value::Number)
            } else {
                None
            }
        }
        _ => None,
    }
}

fn coerce_boolean(value: &serde_json::Value) -> Option<bool> {
    match value {
        serde_json::Value::Bool(flag) => Some(*flag),
        serde_json::Value::String(text) => match text.trim().to_lowercase().as_str() {
            "true" => Some(true),
            "false" => Some(false),
            _ => None,
        },
        _ => None,
    }
}
