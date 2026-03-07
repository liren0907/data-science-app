<script lang="ts">
    import { createEventDispatcher } from "svelte";

    import { csvDataStore, csvDataActions } from "$lib/stores/csvDataStore.js";
    import { uiStateStore, uiStateActions } from "$lib/stores/uiStateStore.js";

    const dispatch = createEventDispatcher();

    // Reactive data from stores
    $: currentFileId = $csvDataStore.currentFileId;
    $: parsedData = currentFileId
        ? $csvDataStore.parsedData.get(currentFileId)
        : [];
    $: columns = currentFileId ? $csvDataStore.columns.get(currentFileId) : [];

    // Table state
    let globalFilter = "";
    let sortColumn = "";
    let sortDirection = "asc"; // 'asc' or 'desc'
    let currentPage = 1;
    let pageSize = $uiStateStore.pageSize;

    // Simplified filtering state
    let columnFilters = new Map(); // Map<columnId, { value: string }>
    let filterDebounceTimer: number;
    let lastFilteredData: any[] = [];
    let filteredData: any[] = [];

    // Debounced filtering to improve performance
    $: if (parsedData && (globalFilter || columnFilters.size > 0)) {
        clearTimeout(filterDebounceTimer);
        filterDebounceTimer = setTimeout(() => {
            const newFilteredData = filterDataSimple(
                parsedData,
                globalFilter,
                columnFilters,
            );
            if (
                JSON.stringify(newFilteredData) !==
                JSON.stringify(lastFilteredData)
            ) {
                lastFilteredData = [...newFilteredData]; // Create shallow copy
                filteredData = [...newFilteredData];
            }
        }, 150); // 150ms debounce
    } else if (parsedData) {
        // No filters applied, use all data
        filteredData = [...parsedData];
        lastFilteredData = [...parsedData];
    }

    $: sortedData = sortData(filteredData, sortColumn, sortDirection);
    $: paginatedData = paginateData(sortedData, currentPage, pageSize);

    // Update filtered data in store (debounced to avoid too many updates)
    $: if (currentFileId && filteredData && filteredData !== lastFilteredData) {
        csvDataActions.setFilteredData(currentFileId, filteredData);
    }

    // Table info
    $: tableInfo = {
        totalRows: parsedData.length,
        filteredRows: filteredData.length,
        currentPage,
        totalPages: Math.ceil(filteredData.length / pageSize),
        startRow: (currentPage - 1) * pageSize + 1,
        endRow: Math.min(currentPage * pageSize, filteredData.length),
    };

    // Data manipulation functions
    function filterData(data: any[], filter: string) {
        if (!filter || !data) return data;

        const lowerFilter = filter.toLowerCase();
        return data.filter((row) =>
            Object.values(row).some((value) =>
                String(value).toLowerCase().includes(lowerFilter),
            ),
        );
    }

    // Optimized filtering with early exit and caching
    function filterDataSimple(
        data: any[],
        globalFilter: string,
        columnFilters: Map<string, any>,
    ) {
        if (!data || data.length === 0) return [];

        // Prepare filter values for performance
        const globalFilterLower = globalFilter?.trim()?.toLowerCase() || "";
        const hasGlobalFilter = globalFilterLower.length > 0;
        const columnFilterEntries = Array.from(columnFilters.entries()).filter(
            ([_, value]) => value?.trim(),
        );

        // Early exit if no filters
        if (!hasGlobalFilter && columnFilterEntries.length === 0) {
            return data;
        }

        return data.filter((row) => {
            // Global filter check (early exit for performance)
            if (hasGlobalFilter) {
                const globalMatch = Object.values(row).some((value) =>
                    String(value).toLowerCase().includes(globalFilterLower),
                );
                if (!globalMatch) return false;
            }

            // Column-specific filters check (all must match)
            for (const [columnId, filterValue] of columnFilterEntries) {
                const cellValue = String(row[columnId] || "").toLowerCase();
                const filter = filterValue.toLowerCase();
                if (!cellValue.includes(filter)) {
                    return false; // Early exit on first mismatch
                }
            }

            return true;
        });
    }

    function sortData(data: any[], column: string, direction: string) {
        if (!column || !data) return data;

        return [...data].sort((a, b) => {
            const aVal = a[column];
            const bVal = b[column];

            // Handle null/undefined values
            if (aVal == null && bVal == null) return 0;
            if (aVal == null) return direction === "asc" ? -1 : 1;
            if (bVal == null) return direction === "asc" ? 1 : -1;

            // Sort based on type
            let comparison = 0;
            if (typeof aVal === "number" && typeof bVal === "number") {
                comparison = aVal - bVal;
            } else {
                comparison = String(aVal).localeCompare(String(bVal));
            }

            return direction === "asc" ? comparison : -comparison;
        });
    }

    function paginateData(data: any[], page: number, size: number) {
        const startIndex = (page - 1) * size;
        const endIndex = startIndex + size;
        return data.slice(startIndex, endIndex);
    }

    // Event handlers
    function handleGlobalFilterChange(event: Event) {
        const target = event.target as HTMLInputElement;
        globalFilter = target.value;
        currentPage = 1; // Reset to first page when filtering
    }

    function handleSort(columnId: string) {
        if (sortColumn === columnId) {
            sortDirection = sortDirection === "asc" ? "desc" : "asc";
        } else {
            sortColumn = columnId;
            sortDirection = "asc";
        }
        currentPage = 1; // Reset to first page when sorting
    }

    function handlePageSizeChange(event: Event) {
        const target = event.target as HTMLSelectElement;
        pageSize = parseInt(target.value);
        currentPage = 1;
        uiStateActions.setPageSize(pageSize);
    }

    function handlePageChange(page: number) {
        currentPage = page;
        uiStateActions.setCurrentPage(page);
    }

    // Simplified filter management functions
    function clearColumnFilter(columnId: string) {
        columnFilters.delete(columnId);
        columnFilters = columnFilters; // Trigger reactivity
        currentPage = 1;
    }

    function clearAllFilters() {
        columnFilters.clear();
        columnFilters = columnFilters;
        globalFilter = "";
        currentPage = 1;
    }

    function handleColumnFilterInput(columnId: string, event: Event) {
        const target = event.target as HTMLInputElement;
        const value = target.value;
        if (value.trim() === "") {
            columnFilters.delete(columnId);
        } else {
            columnFilters.set(columnId, value.trim());
        }
        columnFilters = columnFilters;
        currentPage = 1;
    }

    // Utility functions
    function formatCellValue(value: any, type: string) {
        if (value === null || value === undefined || value === "") {
            return "null";
        }

        switch (type) {
            case "number":
                return typeof value === "number"
                    ? value.toLocaleString()
                    : value;
            case "date":
                try {
                    const date = new Date(value);
                    return isNaN(date.getTime())
                        ? value
                        : date.toLocaleDateString();
                } catch {
                    return value;
                }
            case "boolean":
                return value ? "true" : "false";
            default:
                return String(value);
        }
    }

    function getSortIcon(columnId: string) {
        if (sortColumn !== columnId) return "↕";
        return sortDirection === "asc" ? "↑" : "↓";
    }

    function getColumnWidth(type: string) {
        switch (type) {
            case "number":
                return 120;
            case "date":
                return 120;
            case "boolean":
                return 80;
            default:
                return 150;
        }
    }

    // Export current view with simplified filters
    function exportCurrentView() {
        dispatch("export", {
            data: filteredData,
            columns: columns,
            filter: globalFilter,
            columnFilters: Array.from(columnFilters.entries()),
            sortColumn,
            sortDirection,
        });
    }
</script>

{#if currentFileId && parsedData.length > 0}
    <div class="data-table-container">
        <!-- Compact Table Header -->
        <div class="compact-table-header">
            <!-- Left Section: Search & Filters -->
            <div class="header-left">
                <div class="search-container">
                    <input
                        type="text"
                        class="search-input-compact"
                        placeholder="Search all columns..."
                        bind:value={globalFilter}
                        on:input={handleGlobalFilterChange}
                    />
                    <span class="search-icon">🔍</span>
                </div>

                <!-- Compact Filter & Info -->
                <div class="compact-info">
                    {#if columnFilters.size > 0}
                        <span class="filters-indicator">
                            🔍 {columnFilters.size} filter{columnFilters.size !==
                            1
                                ? "s"
                                : ""}
                        </span>
                    {/if}
                    <span class="entries-info">
                        {tableInfo.startRow}-{tableInfo.endRow} of {tableInfo.filteredRows}
                        {#if tableInfo.filteredRows !== tableInfo.totalRows}
                            ({tableInfo.totalRows} total)
                        {/if}
                    </span>
                </div>
            </div>

            <!-- Right Section: Controls -->
            <div class="header-right">
                <!-- Page Size Selector -->
                <select
                    class="page-size-select-compact"
                    value={pageSize}
                    on:change={handlePageSizeChange}
                >
                    <option value={10}>10</option>
                    <option value={25}>25</option>
                    <option value={50}>50</option>
                    <option value={100}>100</option>
                </select>

                <!-- Clear All Filters Button -->
                {#if globalFilter || columnFilters.size > 0}
                    <button
                        class="control-btn-compact clear-all-btn"
                        on:click={clearAllFilters}
                        title="Clear All Filters"
                    >
                        🗑️
                    </button>
                {/if}

                <!-- Export Button -->
                <button
                    class="control-btn-compact export-btn"
                    on:click={exportCurrentView}
                    title="Export Data"
                >
                    📤
                </button>

                <!-- Fullscreen Toggle -->
                <button
                    class="control-btn-compact"
                    on:click={() => uiStateActions.toggleFullscreen()}
                    title={$uiStateStore.fullscreenMode
                        ? "Exit Fullscreen"
                        : "Enter Fullscreen"}
                >
                    {$uiStateStore.fullscreenMode ? "🪟" : "⛶"}
                </button>
            </div>
        </div>

        <!-- Data Table -->
        <div
            class="table-wrapper"
            class:fullscreen={$uiStateStore.fullscreenMode}
        >
            <table class="data-table">
                <!-- Table Header with Inline Filters -->
                <thead>
                    <!-- Column Names Row -->
                    <tr>
                        {#each columns as column}
                            <th
                                class="table-header"
                                class:sorted={sortColumn === column.id}
                                on:click={() => handleSort(column.id)}
                                style="min-width: {getColumnWidth(
                                    column.type,
                                )}px"
                            >
                                <div class="header-content">
                                    <span class="column-name"
                                        >{column.name}</span
                                    >
                                    <span class="sort-icon"
                                        >{getSortIcon(column.id)}</span
                                    >
                                </div>
                            </th>
                        {/each}
                    </tr>
                    <!-- Filter Row -->
                    <tr class="filter-row">
                        {#each columns as column}
                            <th class="filter-header">
                                <div class="column-filter-container">
                                    <input
                                        type="text"
                                        class="column-filter-input"
                                        placeholder="Filter {column.name}..."
                                        value={columnFilters.get(column.id) ||
                                            ""}
                                        on:input={(e) =>
                                            handleColumnFilterInput(
                                                column.id,
                                                e,
                                            )}
                                    />
                                    {#if columnFilters.has(column.id)}
                                        <button
                                            class="clear-column-filter-btn"
                                            on:click={() =>
                                                clearColumnFilter(column.id)}
                                            title="Clear filter"
                                        >
                                            ✕
                                        </button>
                                    {/if}
                                </div>
                            </th>
                        {/each}
                    </tr>
                </thead>

                <!-- Table Body -->
                <tbody>
                    {#each paginatedData as row}
                        <tr class="table-row">
                            {#each columns as column}
                                <td class="table-cell">
                                    {formatCellValue(
                                        row[column.id],
                                        column.type,
                                    )}
                                </td>
                            {/each}
                        </tr>
                    {/each}
                </tbody>
            </table>
        </div>

        <!-- Pagination -->
        <div class="pagination-container">
            <div class="pagination-info">
                Page {tableInfo.currentPage} of {tableInfo.totalPages}
            </div>

            <div class="pagination-controls">
                <button
                    class="pagination-btn"
                    disabled={currentPage <= 1}
                    on:click={() => handlePageChange(1)}
                >
                    ⇤ First
                </button>

                <button
                    class="pagination-btn"
                    disabled={currentPage <= 1}
                    on:click={() => handlePageChange(currentPage - 1)}
                >
                    ← Previous
                </button>

                <!-- Page Numbers -->
                <div class="page-numbers">
                    {#each Array.from( { length: Math.min(5, tableInfo.totalPages) }, (_, i) => {
                            const startPage = Math.max(1, currentPage - 2);
                            return startPage + i;
                        }, ).filter((page) => page <= tableInfo.totalPages) as pageNum}
                        <button
                            class="page-number-btn"
                            class:active={pageNum === currentPage}
                            on:click={() => handlePageChange(pageNum)}
                        >
                            {pageNum}
                        </button>
                    {/each}
                </div>

                <button
                    class="pagination-btn"
                    disabled={currentPage >= tableInfo.totalPages}
                    on:click={() => handlePageChange(currentPage + 1)}
                >
                    Next →
                </button>

                <button
                    class="pagination-btn"
                    disabled={currentPage >= tableInfo.totalPages}
                    on:click={() => handlePageChange(tableInfo.totalPages)}
                >
                    Last ⇥
                </button>
            </div>
        </div>
    </div>
{:else}
    <!-- Empty State -->
    <div class="empty-state">
        <div class="empty-state-content">
            <div class="empty-icon">📊</div>
            <h3>No Data Available</h3>
            <p>Upload a CSV file to start visualizing your data</p>
            <button
                class="upload-btn"
                on:click={() => window.scrollTo({ top: 0, behavior: "smooth" })}
            >
                Go to Upload Section
            </button>
        </div>
    </div>
{/if}

<style>
    .data-table-container {
        width: 100%;
        background: #ffffff;
        padding: 0;
        border: 2px solid #0f172a;
        box-sizing: border-box;
    }

    /* Compact Table Header */
    .compact-table-header {
        display: flex;
        justify-content: space-between;
        align-items: center;
        width: 100%;
        padding: 0.75rem;
        background: #0f172a;
        color: #ffffff;
        flex-wrap: wrap;
        gap: 0.75rem;
    }

    .header-left {
        display: flex;
        align-items: center;
        gap: 1rem;
        flex: 1;
    }

    .header-right {
        display: flex;
        align-items: center;
        gap: 0.5rem;
    }

    .compact-info {
        display: flex;
        align-items: center;
        gap: 0.75rem;
        font-size: 0.7rem;
        font-weight: 900;
        color: #94a3b8;
        text-transform: uppercase;
        letter-spacing: 0.1em;
        font-family: ui-monospace, monospace;
    }

    .search-container {
        position: relative;
    }

    .search-input-compact {
        padding: 0.375rem 2rem 0.375rem 0.75rem;
        border: 2px solid #ffffff;
        background: #0f172a;
        color: #ffffff;
        font-size: 0.75rem;
        width: 200px;
        font-family: ui-monospace, monospace;
        text-transform: uppercase;
    }

    .search-input-compact:focus {
        outline: none;
        border-color: #eab308;
    }

    .search-icon {
        position: absolute;
        right: 0.75rem;
        top: 50%;
        transform: translateY(-50%);
        color: #ffffff;
        font-size: 0.75rem;
        pointer-events: none;
    }

    .page-size-select-compact {
        padding: 0.25rem 0.5rem;
        border: 2px solid #ffffff;
        background: #0f172a;
        color: #ffffff;
        font-size: 0.75rem;
        font-weight: 900;
        font-family: ui-monospace, monospace;
    }

    .control-btn-compact {
        background: transparent;
        border: 2px solid #ffffff;
        color: #ffffff;
        padding: 0.375rem;
        cursor: pointer;
        font-size: 0.75rem;
        display: flex;
        align-items: center;
        justify-content: center;
        transition: all 0.05s ease;
    }

    .control-btn-compact:hover {
        background: #eab308;
        color: #0f172a;
        border-color: #eab308;
    }

    /* Table Styles */
    .table-wrapper {
        width: 100%;
        overflow-x: auto;
        border-top: 2px solid #0f172a;
        background: #ffffff;
    }

    .table-wrapper.fullscreen {
        max-height: 80vh;
        overflow-y: auto;
    }

    .data-table {
        width: 100%;
        border-collapse: collapse;
        font-size: 0.75rem;
        font-family: ui-monospace, monospace;
    }

    .table-header {
        background: #f1f5f9;
        padding: 0.75rem;
        text-align: left;
        font-weight: 900;
        color: #0f172a;
        text-transform: uppercase;
        letter-spacing: 0.05em;
        border-bottom: 2px solid #0f172a;
        border-right: 2px solid #0f172a;
        cursor: pointer;
        position: sticky;
        top: 0;
        z-index: 10;
        font-style: italic;
    }

    .table-header:hover {
        background: #e2e8f0;
    }

    .table-header.sorted {
        background: #fef08a; /* Yellow-200 */
    }

    .table-cell {
        padding: 0.5rem 0.75rem;
        border-bottom: 1px solid #e2e8f0;
        border-right: 1px solid #e2e8f0;
        color: #334155;
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
    }

    .table-row:hover {
        background: #f8fafc;
    }

    .table-row:nth-child(even) {
        background: #fafafa;
    }

    /* Column filters */
    .filter-row {
        background: #f8fafc;
    }

    .filter-header {
        padding: 0.5rem;
        border-bottom: 2px solid #0f172a;
        border-right: 2px solid #0f172a;
    }

    .column-filter-container {
        display: flex;
        align-items: center;
        gap: 0.25rem;
    }

    .column-filter-input {
        width: 100%;
        padding: 0.25rem 0.5rem;
        border: 1px solid #cbd5e1;
        font-size: 0.7rem;
        background: #ffffff;
        font-family: inherit;
        text-transform: uppercase;
    }

    .column-filter-input:focus {
        outline: none;
        border-color: #0f172a;
        background: #ffffff;
    }

    .clear-column-filter-btn {
        padding: 0 0.25rem;
        background: #0f172a;
        color: white;
        border: none;
        font-size: 0.6rem;
        cursor: pointer;
        height: 20px;
    }

    /* Pagination */
    .pagination-container {
        display: flex;
        justify-content: space-between;
        align-items: center;
        padding: 0.75rem;
        background: #f8fafc;
        border-top: 2px solid #0f172a;
        flex-wrap: wrap;
        gap: 1rem;
    }

    .pagination-info {
        font-size: 0.7rem;
        font-weight: 900;
        color: #475569;
        font-family: ui-monospace, monospace;
        text-transform: uppercase;
        letter-spacing: 0.05em;
    }

    .pagination-controls {
        display: flex;
        gap: 0.25rem;
    }

    .pagination-btn,
    .page-number-btn {
        padding: 0.4rem 0.75rem;
        border: 2px solid #0f172a;
        background: #ffffff;
        font-size: 0.7rem;
        font-weight: 900;
        cursor: pointer;
        font-family: ui-monospace, monospace;
        text-transform: uppercase;
        letter-spacing: 0.025em;
        transition: all 0.05s ease;
    }

    .pagination-btn:hover:not(:disabled),
    .page-number-btn:hover:not(.active) {
        background: #f1f5f9;
        transform: translate(-1px, -1px);
        box-shadow: 1px 1px 0 #0f172a;
    }

    .pagination-btn:active:not(:disabled),
    .page-number-btn:active:not(.active) {
        transform: translate(0, 0);
        box-shadow: none;
    }

    .pagination-btn:disabled {
        opacity: 0.3;
        cursor: not-allowed;
    }

    .page-number-btn.active {
        background: #eab308;
        color: #0f172a;
    }

    /* Empty State */
    .empty-state {
        padding: 5rem 2rem;
        text-align: center;
        background: #ffffff;
        border: 4px dashed #0f172a;
        margin: 1rem;
    }

    .empty-icon {
        font-size: 3rem;
        margin-bottom: 1rem;
        filter: grayscale(1);
    }

    .empty-state h3 {
        font-family: ui-monospace, monospace;
        font-size: 1.1rem;
        font-weight: 900;
        text-transform: uppercase;
        letter-spacing: 0.1em;
        color: #0f172a;
        margin-bottom: 0.5rem;
        font-style: italic;
    }

    .empty-state p {
        font-size: 0.75rem;
        font-weight: 700;
        color: #64748b;
        margin-bottom: 2rem;
        text-transform: uppercase;
        letter-spacing: 0.05em;
    }

    .upload-btn {
        background: #0f172a;
        color: white;
        border: none;
        padding: 0.75rem 2.5rem;
        font-weight: 900;
        font-size: 0.8rem;
        text-transform: uppercase;
        letter-spacing: 0.1em;
        cursor: pointer;
        font-family: ui-monospace, monospace;
        transition: all 0.1s ease;
    }

    .upload-btn:hover {
        background: #eab308;
        color: #0f172a;
    }

    @media (max-width: 768px) {
        .pagination-container {
            flex-direction: column;
            align-items: center;
        }
        .pagination-info {
            text-align: center;
        }
    }
</style>
