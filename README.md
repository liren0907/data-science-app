# Data Science App

A desktop data science workbench built with SvelteKit and Tauri v2. Load CSV files, inspect and edit data in a spreadsheet-style table, and visualize it interactively with Plotly.js or D3.js — all running locally with a Rust backend.

## Screenshots

### Dashboard
![Dashboard](docs/assets/ss-001.png)

### Table Workspace
![Table Workspace](docs/assets/ss-002.png)

### Data Visualization — Plotly
![Data Visualization Plotly](docs/assets/ss-003.png)

### Data Visualization — D3
![Data Visualization D3](docs/assets/ss-004.png)

## Features

- **Dashboard** — session overview with last activity, dataset count, row count, and a recent datasets registry
- **Table Workspace** — sheet-style data table with import, export, row selection, search/sort/pagination, and a side panel for dataset switching and query controls
- **Data Visualization** — two visualization engines in one view:
  - **Plotly** tab: business-style charts (line, bar, pie, scatter) with KPI stat cards
  - **D3** tab: interactive chart builder with 10 chart types (Bar, Line, Scatter, Histogram, Bubble, Heatmap, Box, Area, Pie, Donut)
- **Sample Data** — one-click sample dataset generation for testing without a real file
- **Embedded Database** — SurrealDB (SurrealKV) stores session state and dataset metadata locally

## Tech Stack

### Frontend
- **SvelteKit 2.0** with Svelte 5
- **Tailwind CSS** + **DaisyUI**
- **Plotly.js** — interactive business charts
- **D3.js** — flexible custom visualizations
- **Tauri API** — IPC bridge to Rust backend

### Backend
- **Tauri v2** + **Rust**
- **SurrealDB** (embedded via SurrealKV) — local persistent storage
- **Tokio** — async runtime
- **Serde / Serde JSON** — serialization
- **csv** crate + **Calamine** — CSV and Excel file processing

## Quick Start

### Prerequisites
- Node.js (v18+)
- Rust (stable)
- Yarn

### Installation

1. Clone the repository
   ```bash
   git clone <repository-url>
   cd data-science-app
   ```

2. Install frontend dependencies
   ```bash
   yarn install
   ```

3. Run in development mode
   ```bash
   yarn tauri dev
   ```

4. Build for production
   ```bash
   yarn tauri build
   ```
