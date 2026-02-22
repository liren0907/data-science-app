# Data Science App Documentation

This document provides a consolidated overview of the application architecture, routing, and backend Tauri commands.

## 1. Frontend Routes & Command Invocations

| Route | Description | Tauri Commands Invoked |
| :--- | :--- | :--- |
| `/dashboard` | Main landing page displaying session statistics and recent datasets. | None (consumes shared state from `csvDataStore`) |
| `/data-visualization` | Workspace for interactive data exploration, visualization (Plotly/D3), and CSV management. | `read_csv_file`, `validate_csv_file`, `analyze_csv_columns`, `export_to_csv`, `open_file_location` |

## 2. Tauri Command Reference

### 1. Data Science Commands (CSV Processing)

| Command | Description | Crate |
| :--- | :--- | :--- |
| `read_csv_file` | Reads CSV content, detects delimiter, and returns content + metadata. | `data-science` |
| `validate_csv_file` | Checks CSV structure, estimates row count, and detects encoding. | `data-science` |
| `analyze_csv_columns` | Infers data types (number/string) and calculates per-column stats. | `data-science` |
| `perform_data_science` | Executes statistical analysis (summary, distribution, etc.) on a file. | `data-science` |
| `export_to_csv` | Saves a collection of JSON objects to a physical CSV file. | `data-science` |
| `load_csv_into_store` | Loads a CSV file into the backend's in-memory `CSVDataStore`. | `data-science` |
| `query_csv_data` | Performs filtering, sorting, and pagination on loaded store data. | `data-science` |
| `process_dragged_csv` | Handles native file drops by saving them to a temporary location. | `data-science` |

### 2. Database Commands (Embedded SurrealDB)

| Command | Description | Crate |
| :--- | :--- | :--- |
| `save_config` | **Generic CRUD**: Saves arbitrary JSON content into a specified table. | `database-surrealdb` |
| `get_config` | **Generic CRUD**: Retrieves a configuration by ID or Name. | `database-surrealdb` |
| `update_config` | **Generic CRUD**: Updates a specific field in a database record. | `database-surrealdb` |
| `delete_config` | **Generic CRUD**: Removes a record from the database. | `database-surrealdb` |
| `get_all_configs` | **Generic CRUD**: Returns all records from a specified table. | `database-surrealdb` |
| `create_safety_record`| Creates a new record in the safety monitoring log. | `database-surrealdb` |
| `get_database_stats` | Returns metrics about the current SurrealDB instance. | `database-surrealdb` |
| `reset_database` | Clears all data and reinitializes the database tables. | `database-surrealdb` |

---

## Architecture Note

The application uses a **Modular Rust Backend** structured as a Cargo Workspace:
- **`data-science`**: Specialized in high-performance data processing.
- **`database-surrealdb`**: Handles persistence using an embedded SurrealDB engine (SurrealKV).
- **`data-science-app-backend`**: Orchestrates the Tauri interface and command registration.
