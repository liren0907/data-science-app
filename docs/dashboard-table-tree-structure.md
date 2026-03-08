# Dashboard and Table Workspace Tree Structure

This document describes the current frontend tree structure for the two primary routes:

- `/dashboard`
- `/table`

It is intended as a fast reference for:

- reading the current page composition
- aligning component names
- understanding which layer owns layout, UI, feature logic, and backend invocation

## Layering Model

The current structure follows this pattern:

- `Route` layer
  - owns page layout, high-level composition, and route-level data orchestration
- `Feature / route-local logic`
  - owns state derivation, event handlers, query composition, and Tauri command calls
- `UI primitives / UI patterns`
  - own consistent visual structure and interaction styling

In practice:

- `route` files assemble the page
- `ui` components provide reusable visual building blocks
- route-local functions call `invoke(...)` when backend work is needed

## `/dashboard` Tree

File: [src/routes/dashboard/+page.svelte](/Users/admin/Desktop/003-open-source/data-science-app/src/routes/dashboard/+page.svelte)

```text
/dashboard route
├─ route state
│  ├─ files (derived from csvDataStore.files)
│  └─ stats
│     ├─ totalFiles
│     ├─ totalRows
│     └─ lastActivity
├─ route actions
│  ├─ navigateToTable()
│  │  └─ goto("/table")
│  ├─ loadSampleData()
│  │  ├─ invoke("generate_sample_csv_and_load")
│  │  ├─ csvDataActions.loadTableResult(...)
│  │  └─ goto(`/table?fileId=...`)
│  └─ compactSize()
├─ page layout
│  └─ grid container
│     ├─ Hero panel
│     │  └─ Card
│     │     └─ SectionHeader
│     │        ├─ eyebrow: "System Ready"
│     │        ├─ title: "Data Control Center"
│     │        ├─ description: current session summary
│     │        └─ actions slot
│     │           ├─ Button "Open Table"
│     │           │  └─ Icon "table_view"
│     │           └─ Button "Sample Data"
│     │              └─ Icon "science"
│     ├─ Workflow panel
│     │  └─ Card
│     │     └─ content list
│     │        ├─ Icon "login"
│     │        ├─ Icon "science"
│     │        └─ Icon "history"
│     ├─ Stats row
│     │  ├─ StatCard "Last Activity"
│     │  ├─ StatCard "Datasets"
│     │  └─ StatCard "Row Count"
│     └─ Recent datasets panel
│        └─ TableShell
│           ├─ actions slot
│           │  └─ Button "Access Registry"
│           └─ body
│              ├─ EmptyState
│              │  └─ Button "Sample Data"
│              └─ dataset table
│                 └─ per row
│                    └─ Button "Execute"
```

### Dashboard UI Primitives Used

- [Button.svelte](/Users/admin/Desktop/003-open-source/data-science-app/src/lib/components/ui/Button.svelte)
- [Card.svelte](/Users/admin/Desktop/003-open-source/data-science-app/src/lib/components/ui/Card.svelte)
- [EmptyState.svelte](/Users/admin/Desktop/003-open-source/data-science-app/src/lib/components/ui/EmptyState.svelte)
- [Icon.svelte](/Users/admin/Desktop/003-open-source/data-science-app/src/lib/components/ui/Icon.svelte)
- [SectionHeader.svelte](/Users/admin/Desktop/003-open-source/data-science-app/src/lib/components/ui/SectionHeader.svelte)
- [StatCard.svelte](/Users/admin/Desktop/003-open-source/data-science-app/src/lib/components/ui/StatCard.svelte)
- [TableShell.svelte](/Users/admin/Desktop/003-open-source/data-science-app/src/lib/components/ui/TableShell.svelte)

### Dashboard Backend Touchpoints

- `invoke("generate_sample_csv_and_load")`

There are no other backend command calls in the dashboard route. The dashboard is primarily a launch surface and summary view.

## `/table` Tree

File: [src/routes/table/+page.svelte](/Users/admin/Desktop/003-open-source/data-science-app/src/routes/table/+page.svelte)

```text
/table route
├─ route state
│  ├─ files
│  ├─ currentFileId
│  ├─ currentSchema
│  ├─ currentPage
│  ├─ currentQuery
│  ├─ selectedRows
│  ├─ currentFile
│  ├─ activeRow
│  ├─ activeColumn
│  ├─ toolColumn
│  ├─ toolColumnFilterState
│  ├─ activeFiltersCount
│  ├─ activeDatasetLabel
│  ├─ searchInput
│  ├─ editorValue
│  ├─ newRowValues
│  └─ columnFilters
├─ lifecycle / session hydration
│  ├─ onMount()
│  │  └─ sync URL with current file id
│  ├─ onDestroy()
│  │  └─ clear debounce timer
│  ├─ initializeWorkspace(fileId)
│  └─ hydrateExistingSession(fileId)
│     ├─ invoke("get_table_schema")
│     ├─ invoke("get_table_page")
│     └─ csvDataActions.loadTableResult(...)
├─ query / filter logic
│  ├─ createQuery(...)
│  ├─ syncFilterState(...)
│  ├─ buildFilters()
│  ├─ buildFilter(...)
│  ├─ loadPage(...)
│  │  └─ invoke("get_table_page")
│  ├─ scheduleRefresh()
│  ├─ updateFilter(...)
│  ├─ updateSearch(...)
│  ├─ updateSort(...)
│  └─ clearQueryControls()
├─ dataset actions
│  ├─ loadSampleData()
│  │  ├─ invoke("generate_sample_csv_and_load")
│  │  ├─ csvDataActions.loadTableResult(...)
│  │  └─ goto(`/table?fileId=...`)
│  ├─ importCsv()
│  │  ├─ open(...)
│  │  ├─ invoke("import_csv_to_store")
│  │  ├─ csvDataActions.loadTableResult(...)
│  │  └─ goto(`/table?fileId=...`)
│  └─ exportCurrentView()
│     ├─ save(...)
│     ├─ invoke("export_table_csv")
│     └─ invoke("open_file_location")
├─ sheet interaction logic
│  ├─ selectCell(...)
│  ├─ resetEditorValue()
│  ├─ saveSelectedCell()
│  │  └─ invoke("update_table_cell")
│  ├─ addRow()
│  │  └─ invoke("insert_table_row")
│  ├─ deleteSelected()
│  │  └─ invoke("delete_table_rows")
│  ├─ toggleSelectedRow(...)
│  ├─ selectDataset(...)
│  ├─ coerceValueForColumn(...)
│  ├─ formatInputValue(...)
│  ├─ cellDisplayValue(...)
│  ├─ cellIsActive(...)
│  ├─ inputType(...)
│  ├─ filterSummary(...)
│  └─ sortLabel(...)
├─ page layout
│  ├─ Hero panel
│  │  └─ Card
│  │     └─ Toolbar
│  │        ├─ lead slot
│  │        │  └─ SectionHeader
│  │        └─ actions slot
│  │           ├─ Button "Import CSV"
│  │           ├─ Button "Sample Data"
│  │           ├─ Button "Export"
│  │           └─ Button "Visualization"
│  ├─ error panel
│  │  └─ Card
│  └─ main two-column layout
│     ├─ center column
│     │  └─ TableShell "Sheet"
│     │     ├─ header actions
│     │     │  ├─ Button "Delete Selected"
│     │     │  └─ Button "Reset Query"
│     │     ├─ body
│     │     │  ├─ EmptyState (when no dataset)
│     │     │  └─ sheet table
│     │     │     ├─ checkbox column
│     │     │     ├─ data columns
│     │     │     └─ selectable cell buttons
│     │     └─ footer
│     │        ├─ pagination summary text
│     │        └─ pagination buttons
│     │           ├─ First
│     │           ├─ Previous
│     │           ├─ Next
│     │           └─ Last
│     └─ right column
│        ├─ stats grid
│        │  ├─ StatCard "Rows"
│        │  ├─ StatCard "Columns"
│        │  ├─ StatCard "Dirty"
│        │  └─ StatCard "Sort"
│        ├─ Dataset panel
│        │  └─ Card
│        │     └─ Select dataset
│        ├─ Query panel
│        │  └─ Card
│        │     ├─ Input global search
│        │     ├─ Select page size
│        │     ├─ Select sort column
│        │     ├─ Select sort direction
│        │     └─ Button reset query
│        ├─ Column Tools panel
│        │  └─ Card
│        │     ├─ EmptyState (when no schema)
│        │     └─ column detail tools
│        │        ├─ Select active column
│        │        ├─ schema summary boxes
│        │        ├─ filter controls
│        │        │  ├─ number filters
│        │        │  ├─ boolean filter
│        │        │  ├─ date filters
│        │        │  └─ text filters
│        │        └─ sample values chips
│        ├─ Cell Editor panel
│        │  └─ Card
│        │     ├─ EmptyState (when no cell selected)
│        │     └─ editor content
│        │        ├─ row/column summary
│        │        ├─ Input or Select editor
│        │        ├─ Button "Save Cell"
│        │        └─ Button "Reset"
│        └─ Add Row panel
│           └─ Card
│              ├─ EmptyState (when no dataset)
│              └─ row form
│                 ├─ per-column Input or Select
│                 └─ Button "Insert Row"
└─ loading overlay
```

### Table Workspace UI Primitives Used

- [Button.svelte](/Users/admin/Desktop/003-open-source/data-science-app/src/lib/components/ui/Button.svelte)
- [Card.svelte](/Users/admin/Desktop/003-open-source/data-science-app/src/lib/components/ui/Card.svelte)
- [EmptyState.svelte](/Users/admin/Desktop/003-open-source/data-science-app/src/lib/components/ui/EmptyState.svelte)
- [Icon.svelte](/Users/admin/Desktop/003-open-source/data-science-app/src/lib/components/ui/Icon.svelte)
- [Input.svelte](/Users/admin/Desktop/003-open-source/data-science-app/src/lib/components/ui/Input.svelte)
- [SectionHeader.svelte](/Users/admin/Desktop/003-open-source/data-science-app/src/lib/components/ui/SectionHeader.svelte)
- [Select.svelte](/Users/admin/Desktop/003-open-source/data-science-app/src/lib/components/ui/Select.svelte)
- [StatCard.svelte](/Users/admin/Desktop/003-open-source/data-science-app/src/lib/components/ui/StatCard.svelte)
- [TableShell.svelte](/Users/admin/Desktop/003-open-source/data-science-app/src/lib/components/ui/TableShell.svelte)
- [Toolbar.svelte](/Users/admin/Desktop/003-open-source/data-science-app/src/lib/components/ui/Toolbar.svelte)

### Table Workspace Backend Touchpoints

The route directly orchestrates all major Tauri command calls:

- `invoke("get_table_schema")`
- `invoke("get_table_page")`
- `invoke("generate_sample_csv_and_load")`
- `invoke("import_csv_to_store")`
- `invoke("export_table_csv")`
- `invoke("open_file_location")`
- `invoke("update_table_cell")`
- `invoke("insert_table_row")`
- `invoke("delete_table_rows")`

## Naming Alignment Rules

The current tree suggests this naming split:

- `Route`
  - page-level composition and orchestration
- `UI primitives`
  - generic design-system components such as `Button`, `Input`, `Card`, `Select`
- `UI patterns`
  - reusable page blocks such as `SectionHeader`, `Toolbar`, `StatCard`, `TableShell`, `EmptyState`
- `Feature-local logic`
  - route-local functions that build queries, manage selection, and call backend commands

Recommended naming guideline:

- use `ui/` for reusable primitives and reusable patterns
- keep `route` files as orchestration and composition only
- introduce feature components only when a route block becomes reusable or too large to read comfortably

## Current Reading Shortcut

If you need to read the two pages quickly:

1. Start from the route file.
2. Identify the top-level layout blocks.
3. Map each block to either:
   - route-only markup
   - a UI primitive
   - a UI pattern
   - a backend action handler
4. Trace `invoke(...)` calls last, because those define the actual data workflow boundaries.

This makes it easier to align component names before further refactors or high-speed feature work.
