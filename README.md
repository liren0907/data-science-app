# Data Science App

A modern, high-performance application for data analysis and visualization, built with SvelteKit, Tauri v2, and Rust. Features a powerful CSV analysis engine and embedded SurrealDB integration.

## Technical Stack & Dependencies

### Frontend
- **Framework**: SvelteKit 2.0
- **Styling**: Tailwind CSS / DaisyUI
- **Visualization**: D3.js / Plotly.js
- **Integration**: Tauri API

### Backend
- **Core**: Tauri v2 / Rust
- **Database**: SurrealDB (Embedded via SurrealKV)
- **Async Runtime**: Tokio
- **Serialization**: Serde / Serde JSON
- **Data Processing**: CSV Crate / Calamine

## Features

### Data Analysis
- High-Performance CSV Processing
- Automated Statistical Analysis
- Data Quality Assessment
- Interactive Visualization

### Database Management
- Embedded Database Engine
- Flexible CRUD Interface
- Persistence Management

## Quick Start

### Prerequisites
- Node.js (v18+)
- Rust (stable)
- Yarn

### Installation

1. **Clone the repository**
   ```bash
   git clone [repository-url]
   cd data-science-app
   ```

2. **Install frontend dependencies**
   ```bash
   yarn install
   ```

3. **Run in development mode**
   ```bash
   yarn tauri dev
   ```
