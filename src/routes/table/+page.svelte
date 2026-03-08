<script lang="ts">
    import { goto } from "$app/navigation";
    import { page } from "$app/stores";
    import { onDestroy, onMount } from "svelte";
    import { invoke } from "@tauri-apps/api/core";
    import { open, save } from "@tauri-apps/plugin-dialog";

    import Button from "$lib/components/ui/Button.svelte";
    import Card from "$lib/components/ui/Card.svelte";
    import EmptyState from "$lib/components/ui/EmptyState.svelte";
    import Icon from "$lib/components/ui/Icon.svelte";
    import Input from "$lib/components/ui/Input.svelte";
    import SectionHeader from "$lib/components/ui/SectionHeader.svelte";
    import Select from "$lib/components/ui/Select.svelte";
    import StatCard from "$lib/components/ui/StatCard.svelte";
    import TableShell from "$lib/components/ui/TableShell.svelte";
    import Toolbar from "$lib/components/ui/Toolbar.svelte";
    import { csvDataActions, csvDataStore } from "$lib/stores/csvDataStore.js";
    import { uiStateActions } from "$lib/stores/uiStateStore.js";

    interface TableColumnSchema {
        id: string;
        name: string;
        data_type: string;
        nullable: boolean;
        unique_count: number;
        null_percentage: number;
        filter_operators: string[];
        sample_values: string[];
    }

    interface TableRow {
        row_id: string;
        values: Record<string, any>;
    }

    interface TablePageResult {
        rows: TableRow[];
        total_rows: number;
        filtered_rows: number;
        current_page: number;
        total_pages: number;
        page_size: number;
        has_next: boolean;
        has_prev: boolean;
    }

    interface FileSummary {
        id: string;
        name: string;
        path: string;
        size: number | string;
        rowCount?: number;
        columnCount?: number;
        uploadedAt: string;
        dirty?: boolean;
    }

    interface TableQuery {
        file_id: string;
        page: number;
        page_size: number;
        search: string | null;
        filters: Array<{
            column: string;
            operator: string;
            value: any;
            secondary_value?: any;
            case_sensitive: boolean;
        }>;
        sort: null | {
            column: string;
            direction: "asc" | "desc";
            case_sensitive: boolean;
        };
    }

    const DEFAULT_PAGE_SIZE = 25;

    let loading = false;
    let errorMessage = "";
    let searchInput = "";
    let refreshTimer: ReturnType<typeof setTimeout> | null = null;
    let initializedFileId: string | null = null;
    let toolColumnId: string | null = null;
    let activeRowId: string | null = null;
    let activeColumnId: string | null = null;
    let editorValue = "";
    let editorSyncKey = "";
    let newRowValues: Record<string, string> = {};
    let columnFilters: Record<string, Record<string, string>> = {};

    $: files = (($csvDataStore.files as FileSummary[]) || []) as FileSummary[];
    $: currentFileId =
        $page.url.searchParams.get("fileId") || $csvDataStore.currentFileId;
    $: currentSchema =
        (currentFileId && $csvDataStore.schema.get(currentFileId)) || [];
    $: currentPage =
        (currentFileId && $csvDataStore.currentPageResult.get(currentFileId)) ||
        null;
    $: currentQuery =
        (currentFileId && $csvDataStore.currentQuery.get(currentFileId)) ||
        null;
    $: selectedRows = currentFileId
        ? Array.from($csvDataStore.selection.get(currentFileId) || [])
        : [];
    $: currentFile =
        (files.find((file: FileSummary) => file.id === currentFileId) ||
            null) as FileSummary | null;
    $: activeRow =
        activeRowId && currentPage
            ? currentPage.rows.find((row: TableRow) => row.row_id === activeRowId) ||
              null
            : null;
    $: activeColumn =
        activeColumnId && currentSchema.length > 0
            ? currentSchema.find(
                  (column: TableColumnSchema) => column.id === activeColumnId,
              ) || null
            : null;
    $: toolColumn =
        toolColumnId && currentSchema.length > 0
            ? currentSchema.find(
                  (column: TableColumnSchema) => column.id === toolColumnId,
              ) || null
            : null;
    $: toolColumnFilterState = toolColumnId
        ? columnFilters[toolColumnId] || {}
        : {};
    $: activeFiltersCount = buildFilters().length;
    $: activeDatasetLabel = currentFile?.name || "Active Session";

    $: if (currentSchema.length > 0) {
        if (
            activeColumnId &&
            currentSchema.some(
                (column: TableColumnSchema) => column.id === activeColumnId,
            )
        ) {
            toolColumnId = activeColumnId;
        } else if (
            !toolColumnId ||
            !currentSchema.some(
                (column: TableColumnSchema) => column.id === toolColumnId,
            )
        ) {
            toolColumnId = currentSchema[0].id;
        }
    } else {
        toolColumnId = null;
    }

    $: if (
        activeRowId &&
        currentPage &&
        !currentPage.rows.some((row: TableRow) => row.row_id === activeRowId)
    ) {
        activeRowId = null;
        activeColumnId = null;
    }

    $: {
        const liveValue =
            activeRow && activeColumn
                ? formatInputValue(activeRow.values[activeColumn.id])
                : "";
        const nextKey = `${activeRowId || ""}:${activeColumnId || ""}:${liveValue}`;
        if (nextKey !== editorSyncKey) {
            editorSyncKey = nextKey;
            editorValue = liveValue;
        }
    }

    $: if (currentFileId && currentFileId !== initializedFileId) {
        initializedFileId = currentFileId;
        activeRowId = null;
        activeColumnId = null;
        initializeWorkspace(currentFileId);
    }

    onMount(() => {
        if ($csvDataStore.currentFileId && !$page.url.searchParams.get("fileId")) {
            goto(`/table?fileId=${$csvDataStore.currentFileId}`, {
                replaceState: true,
                noScroll: true,
            });
        }
    });

    onDestroy(() => {
        if (refreshTimer) {
            clearTimeout(refreshTimer);
        }
    });

    async function initializeWorkspace(fileId: string) {
        errorMessage = "";

        const storeSchema = $csvDataStore.schema.get(fileId);
        const storePage = $csvDataStore.currentPageResult.get(fileId);
        const storeQuery = $csvDataStore.currentQuery.get(fileId);

        if (storeSchema && storePage && storeQuery) {
            searchInput = storeQuery.search || "";
            syncFilterState(storeSchema, storeQuery.filters || []);
            csvDataActions.setCurrentFile(fileId);
            return;
        }

        await hydrateExistingSession(fileId);
    }

    async function hydrateExistingSession(fileId: string) {
        loading = true;
        uiStateActions.setLoading(true, "Loading table workspace...");
        try {
            const [schema, pageResult] = await Promise.all([
                invoke<TableColumnSchema[]>("get_table_schema", { fileId }),
                invoke<TablePageResult>("get_table_page", {
                    query: createQuery(fileId),
                }),
            ]);

            csvDataActions.loadTableResult({
                file_id: fileId,
                file_path: "",
                file_name: "Active Session",
                headers: schema.map((column) => column.name),
                metadata: {
                    row_count: pageResult.total_rows,
                    column_count: schema.length,
                    file_size: 0,
                    encoding: "UTF-8",
                    delimiter: ",",
                    has_headers: true,
                    estimated_memory_usage: 0,
                },
                schema,
                preview_page: pageResult,
            });
            searchInput = "";
            syncFilterState(schema, []);
            csvDataActions.setCurrentFile(fileId);
        } catch (error) {
            errorMessage = String(error);
        } finally {
            loading = false;
            uiStateActions.setLoading(false);
        }
    }

    function createQuery(
        fileId: string,
        overrides: Partial<TableQuery> = {},
    ): TableQuery {
        const current = $csvDataStore.currentQuery.get(fileId);
        const base: TableQuery =
            current || {
                file_id: fileId,
                page: 1,
                page_size: DEFAULT_PAGE_SIZE,
                search: null,
                filters: [],
                sort: null,
            };

        return {
            ...base,
            ...overrides,
            file_id: fileId,
        };
    }

    function syncFilterState(
        schema: TableColumnSchema[],
        filters: TableQuery["filters"],
    ) {
        const nextFilters: Record<string, Record<string, string>> = {};
        for (const column of schema) {
            nextFilters[column.id] = {
                value: "",
                exact: "",
                min: "",
                max: "",
                from: "",
                to: "",
                bool: "",
            };
        }

        for (const filter of filters) {
            const state = nextFilters[filter.column];
            if (!state) continue;

            if (filter.operator === "contains") {
                state.value = stringifyFilterValue(filter.value);
            }
            if (filter.operator === "equals") {
                if (typeof filter.value === "boolean") {
                    state.bool = stringifyFilterValue(filter.value);
                } else {
                    state.exact = stringifyFilterValue(filter.value);
                }
            }
            if (filter.operator === "min") {
                state.min = stringifyFilterValue(filter.value);
            }
            if (filter.operator === "max") {
                state.max = stringifyFilterValue(filter.value);
            }
            if (filter.operator === "between") {
                if (
                    schema.find((column) => column.id === filter.column)?.data_type ===
                    "date"
                ) {
                    state.from = stringifyFilterValue(filter.value);
                    state.to = stringifyFilterValue(filter.secondary_value);
                } else {
                    state.min = stringifyFilterValue(filter.value);
                    state.max = stringifyFilterValue(filter.secondary_value);
                }
            }
            if (filter.operator === "from") {
                state.from = stringifyFilterValue(filter.value);
            }
            if (filter.operator === "to") {
                state.to = stringifyFilterValue(filter.value);
            }
        }

        columnFilters = nextFilters;
        newRowValues = schema.reduce(
            (values, column) => ({ ...values, [column.id]: "" }),
            {},
        );
    }

    function stringifyFilterValue(value: any) {
        if (value === null || value === undefined) return "";
        return String(value);
    }

    function buildFilters() {
        return currentSchema.flatMap((column: TableColumnSchema) => {
            const state = columnFilters[column.id] || {};

            if (column.data_type === "number") {
                if (state.exact) {
                    return [
                        buildFilter(column.id, "equals", Number(state.exact)),
                    ];
                }
                if (state.min && state.max) {
                    return [
                        buildFilter(
                            column.id,
                            "between",
                            Number(state.min),
                            Number(state.max),
                        ),
                    ];
                }
                if (state.min) {
                    return [buildFilter(column.id, "min", Number(state.min))];
                }
                if (state.max) {
                    return [buildFilter(column.id, "max", Number(state.max))];
                }
                return [];
            }

            if (column.data_type === "boolean") {
                if (!state.bool) return [];
                return [buildFilter(column.id, "equals", state.bool === "true")];
            }

            if (column.data_type === "date") {
                if (state.from && state.to) {
                    return [
                        buildFilter(column.id, "between", state.from, state.to),
                    ];
                }
                if (state.from) {
                    return [buildFilter(column.id, "from", state.from)];
                }
                if (state.to) {
                    return [buildFilter(column.id, "to", state.to)];
                }
                return [];
            }

            if (state.exact) {
                return [buildFilter(column.id, "equals", state.exact)];
            }
            if (state.value) {
                return [buildFilter(column.id, "contains", state.value)];
            }
            return [];
        });
    }

    function buildFilter(
        column: string,
        operator: string,
        value: any,
        secondaryValue?: any,
    ) {
        return {
            column,
            operator,
            value,
            secondary_value: secondaryValue,
            case_sensitive: false,
        };
    }

    async function loadPage(overrides: Partial<TableQuery> = {}) {
        if (!currentFileId) return;

        loading = true;
        errorMessage = "";
        const query = createQuery(currentFileId, {
            page: overrides.page ?? currentQuery?.page ?? 1,
            page_size:
                overrides.page_size ??
                currentQuery?.page_size ??
                DEFAULT_PAGE_SIZE,
            search:
                overrides.search !== undefined
                    ? overrides.search
                    : searchInput.trim() || null,
            filters: overrides.filters ?? buildFilters(),
            sort:
                overrides.sort !== undefined
                    ? overrides.sort
                    : currentQuery?.sort || null,
        });

        uiStateActions.setLoading(true, "Refreshing table data...");
        try {
            const pageResult = await invoke<TablePageResult>("get_table_page", {
                query,
            });
            csvDataActions.setTablePage(currentFileId, pageResult, query);
            csvDataActions.clearSelection(currentFileId);
            csvDataActions.setCurrentFile(currentFileId);
        } catch (error) {
            errorMessage = String(error);
        } finally {
            loading = false;
            uiStateActions.setLoading(false);
        }
    }

    function scheduleRefresh() {
        if (refreshTimer) {
            clearTimeout(refreshTimer);
        }
        refreshTimer = setTimeout(() => {
            loadPage({ page: 1 });
        }, 250);
    }

    function updateFilter(columnId: string, key: string, value: string) {
        columnFilters = {
            ...columnFilters,
            [columnId]: {
                ...(columnFilters[columnId] || {}),
                [key]: value,
            },
        };
        scheduleRefresh();
    }

    function updateSearch(value: string) {
        searchInput = value;
        scheduleRefresh();
    }

    function updateSort(columnId: string, direction: string) {
        loadPage({
            page: 1,
            sort: columnId
                ? {
                      column: columnId,
                      direction: direction === "desc" ? "desc" : "asc",
                      case_sensitive: false,
                  }
                : null,
        });
    }

    function clearQueryControls() {
        searchInput = "";
        syncFilterState(currentSchema, []);
        loadPage({
            page: 1,
            search: null,
            filters: [],
            sort: null,
        });
    }

    async function loadSampleData() {
        loading = true;
        uiStateActions.setLoading(true, "Generating sample dataset...");
        try {
            const result = await invoke("generate_sample_csv_and_load");
            csvDataActions.loadTableResult(result);
            await goto(`/table?fileId=${result.file_id}`, {
                replaceState: true,
                noScroll: true,
            });
        } catch (error) {
            errorMessage = String(error);
        } finally {
            loading = false;
            uiStateActions.setLoading(false);
        }
    }

    async function importCsv() {
        try {
            const selected = await open({
                multiple: false,
                filters: [
                    {
                        name: "CSV Files",
                        extensions: ["csv", "tsv", "txt"],
                    },
                ],
            });

            if (!selected || Array.isArray(selected)) {
                return;
            }

            loading = true;
            uiStateActions.setLoading(true, "Importing dataset...");
            const result = await invoke("import_csv_to_store", {
                filePath: selected,
            });
            csvDataActions.loadTableResult(result);
            await goto(`/table?fileId=${result.file_id}`, {
                replaceState: true,
                noScroll: true,
            });
        } catch (error) {
            errorMessage = String(error);
        } finally {
            loading = false;
            uiStateActions.setLoading(false);
        }
    }

    async function exportCurrentView() {
        if (!currentFileId || !currentFile) return;

        try {
            const exportPath = await save({
                title: "Export CSV",
                defaultPath: `${currentFile.name || "dataset"}-edited.csv`,
                filters: [{ name: "CSV", extensions: ["csv"] }],
            });

            if (!exportPath) return;

            loading = true;
            uiStateActions.setLoading(true, "Exporting CSV...");
            await invoke("export_table_csv", {
                input: {
                    file_id: currentFileId,
                    file_path: exportPath,
                    include_filters: true,
                },
            });
            csvDataActions.markDirty(currentFileId, false);

            if (confirm("Export complete. Open file location?")) {
                await invoke("open_file_location", { filePath: exportPath });
            }
        } catch (error) {
            errorMessage = String(error);
        } finally {
            loading = false;
            uiStateActions.setLoading(false);
        }
    }

    function selectCell(rowId: string, columnId: string) {
        activeRowId = rowId;
        activeColumnId = columnId;
        toolColumnId = columnId;
    }

    function resetEditorValue() {
        editorValue =
            activeRow && activeColumn
                ? formatInputValue(activeRow.values[activeColumn.id])
                : "";
    }

    async function saveSelectedCell() {
        if (!currentFileId || !activeRow || !activeColumn) return;

        try {
            await invoke("update_table_cell", {
                input: {
                    file_id: currentFileId,
                    row_id: activeRow.row_id,
                    column: activeColumn.id,
                    value: coerceValueForColumn(
                        editorValue,
                        activeColumn.data_type,
                    ),
                },
            });
            csvDataActions.markDirty(currentFileId, true);
            await loadPage({ page: currentPage?.current_page || 1 });
        } catch (error) {
            errorMessage = String(error);
        }
    }

    async function addRow() {
        if (!currentFileId) return;

        try {
            await invoke("insert_table_row", {
                input: {
                    file_id: currentFileId,
                    values: Object.fromEntries(
                        currentSchema.map((column: TableColumnSchema) => [
                            column.id,
                            coerceValueForColumn(
                                newRowValues[column.id] || "",
                                column.data_type,
                            ),
                        ]),
                    ),
                },
            });
            csvDataActions.markDirty(currentFileId, true);
            syncFilterState(currentSchema, currentQuery?.filters || []);
            await loadPage({ page: currentPage?.current_page || 1 });
        } catch (error) {
            errorMessage = String(error);
        }
    }

    async function deleteSelected() {
        if (!currentFileId || selectedRows.length === 0) return;

        try {
            await invoke("delete_table_rows", {
                input: {
                    file_id: currentFileId,
                    row_ids: selectedRows,
                },
            });
            csvDataActions.markDirty(currentFileId, true);
            csvDataActions.clearSelection(currentFileId);
            if (selectedRows.includes(activeRowId || "")) {
                activeRowId = null;
                activeColumnId = null;
            }
            await loadPage({ page: currentPage?.current_page || 1 });
        } catch (error) {
            errorMessage = String(error);
        }
    }

    function toggleSelectedRow(rowId: string) {
        if (!currentFileId) return;
        csvDataActions.toggleSelectedRow(currentFileId, rowId);
    }

    function selectDataset(fileId: string) {
        goto(`/table?fileId=${fileId}`, { noScroll: true });
    }

    function coerceValueForColumn(value: string, dataType: string) {
        if (value === "") {
            return null;
        }
        if (dataType === "number") {
            return Number(value);
        }
        if (dataType === "boolean") {
            return value === "true";
        }
        return value;
    }

    function formatInputValue(value: any) {
        if (value === null || value === undefined) return "";
        return String(value);
    }

    function cellDisplayValue(row: TableRow, column: TableColumnSchema) {
        const value = row.values[column.id];
        if (value === null || value === undefined || value === "") return "—";
        return String(value);
    }

    function cellIsActive(rowId: string, columnId: string) {
        return activeRowId === rowId && activeColumnId === columnId;
    }

    function inputType(column: TableColumnSchema) {
        if (column.data_type === "number") return "number";
        if (column.data_type === "date") return "date";
        return "text";
    }

    function filterSummary(columnId: string) {
        const state = columnFilters[columnId] || {};
        return Object.values(state).filter(Boolean).length;
    }

    function sortLabel() {
        if (!currentQuery?.sort) return "None";
        const column =
            currentSchema.find(
                (item: TableColumnSchema) =>
                    item.id === currentQuery.sort?.column,
            )?.name || currentQuery.sort.column;
        return `${column} (${currentQuery.sort.direction})`;
    }
</script>

<svelte:head>
    <title>Table Workspace - Data Science App</title>
</svelte:head>

<div class="max-w-[1600px] mx-auto p-6 space-y-6">
    <Card class="bg-slate-900 text-white" bodyClass="p-5 md:p-6">
        {#snippet children()}
            <Toolbar>
                {#snippet lead()}
                    <SectionHeader
                        eyebrow="Sheet Workspace"
                        title="Table Control Deck"
                        inverted={true}
                    />
                {/snippet}

                {#snippet actions()}
                    <Button variant="primary" size="lg" onclick={importCsv}>
                        <Icon name="upload_file" />
                        Import CSV
                    </Button>
                    <Button
                        variant="outline"
                        size="lg"
                        class="text-white border-white hover:bg-white hover:text-slate-900"
                        onclick={loadSampleData}
                    >
                        <Icon name="science" />
                        Sample Data
                    </Button>
                {/snippet}
            </Toolbar>
        {/snippet}
    </Card>

    {#if errorMessage}
        <Card class="border-red-700 bg-red-50 text-red-700" bodyClass="py-4">
            {#snippet children()}
                <p class="m-0 font-medium">{errorMessage}</p>
            {/snippet}
        </Card>
    {/if}

    <div class="grid grid-cols-1 min-[1400px]:grid-cols-[minmax(0,1fr)_360px] gap-6">
        <div class="space-y-6 min-w-0">
            <TableShell
                title="Sheet"
                eyebrow="Active Dataset"
                subtitle={`${activeDatasetLabel}${currentFile ? ` // ${currentFile.rowCount || currentPage?.total_rows || 0} rows` : ""}`}
            >
                {#snippet actions()}
                    <Button
                        variant="outline"
                        size="sm"
                        onclick={exportCurrentView}
                        disabled={!currentFileId}
                    >
                        <Icon name="download" />
                        Export
                    </Button>
                    <Button
                        variant="outline"
                        size="sm"
                        onclick={deleteSelected}
                        disabled={selectedRows.length === 0}
                    >
                        <Icon name="delete" />
                        Delete Selected
                    </Button>
                    <Button
                        variant="outline"
                        size="sm"
                        onclick={clearQueryControls}
                        disabled={!searchInput && activeFiltersCount === 0 && !currentQuery?.sort}
                    >
                        <Icon name="filter_alt_off" />
                        Reset Query
                    </Button>
                {/snippet}

                {#snippet children()}
                    {#if !currentFileId}
                        <EmptyState
                            title="No Dataset Loaded"
                            description="Import a CSV or generate sample data to begin working in the sheet."
                            icon="table_rows"
                        >
                            {#snippet actions()}
                                <Button variant="primary" onclick={importCsv}>
                                    <Icon name="upload_file" />
                                    Import CSV
                                </Button>
                                <Button variant="outline" onclick={loadSampleData}>
                                    <Icon name="science" />
                                    Sample Data
                                </Button>
                            {/snippet}
                        </EmptyState>
                    {:else}
                        <div class="overflow-x-auto bg-white">
                            <table class="table table-pin-rows border-collapse w-full">
                                <thead>
                                    <tr class="bg-slate-50 text-slate-700 border-b border-slate-200">
                                        <th class="w-14 text-center text-[11px] font-black uppercase tracking-[0.14em]">
                                            #
                                        </th>
                                        <th class="w-12 text-center">
                                            <input
                                                type="checkbox"
                                                class="checkbox checkbox-sm rounded-none"
                                                checked={currentPage?.rows?.length > 0 && selectedRows.length === currentPage.rows.length}
                                                onchange={() => {
                                                    if (!currentFileId || !currentPage) return;
                                                    if (selectedRows.length === currentPage.rows.length) {
                                                        csvDataActions.clearSelection(currentFileId);
                                                    } else {
                                                        csvDataActions.setSelection(
                                                            currentFileId,
                                                            currentPage.rows.map((row: TableRow) => row.row_id),
                                                        );
                                                    }
                                                }}
                                            />
                                        </th>
                                        {#each currentSchema as column}
                                            <th class="min-w-[180px] text-[11px] font-black uppercase tracking-[0.14em] text-slate-500">
                                                <button
                                                    type="button"
                                                    class="flex w-full items-center justify-between gap-3 text-left hover:text-slate-900 transition-colors"
                                                    onclick={() => {
                                                        toolColumnId = column.id;
                                                        activeColumnId = column.id;
                                                    }}
                                                >
                                                    <span>{column.name}</span>
                                                    {#if currentQuery?.sort?.column === column.id}
                                                        <span class="text-slate-900">
                                                            {currentQuery.sort.direction === "asc"
                                                                ? "↑"
                                                                : "↓"}
                                                        </span>
                                                    {/if}
                                                </button>
                                            </th>
                                        {/each}
                                    </tr>
                                </thead>
                                <tbody>
                                    {#each currentPage?.rows || [] as row, index}
                                        <tr
                                            class:bg-yellow-50={activeRowId === row.row_id}
                                            class="border-b border-slate-100"
                                        >
                                            <td class="text-center text-xs font-mono text-slate-500">
                                                {((currentPage?.current_page || 1) - 1) *
                                                    (currentPage?.page_size || DEFAULT_PAGE_SIZE) +
                                                    index +
                                                    1}
                                            </td>
                                            <td class="text-center">
                                                <input
                                                    type="checkbox"
                                                    class="checkbox checkbox-sm rounded-none"
                                                    checked={selectedRows.includes(row.row_id)}
                                                    onchange={() => toggleSelectedRow(row.row_id)}
                                                />
                                            </td>
                                            {#each currentSchema as column}
                                                <td class="p-0 min-w-[180px]">
                                                    <button
                                                        type="button"
                                                        class:border-yellow-500={cellIsActive(row.row_id, column.id)}
                                                        class:bg-yellow-100={cellIsActive(row.row_id, column.id)}
                                                        class="w-full min-h-[44px] px-3 py-2 text-left align-top border border-transparent hover:bg-slate-50 transition-colors"
                                                        onclick={() => selectCell(row.row_id, column.id)}
                                                    >
                                                        <div class="truncate text-sm text-slate-900">
                                                            {cellDisplayValue(row, column)}
                                                        </div>
                                                    </button>
                                                </td>
                                            {/each}
                                        </tr>
                                    {/each}
                                </tbody>
                            </table>
                        </div>
                    {/if}
                {/snippet}

                {#snippet footer()}
                    <div class="text-sm font-medium text-slate-600">
                        {#if currentPage}
                            Showing page {currentPage.current_page} of {currentPage.total_pages}
                            ({currentPage.filtered_rows} filtered / {currentPage.total_rows} total)
                        {/if}
                    </div>
                    <div class="flex flex-wrap gap-2">
                        <Button
                            variant="outline"
                            size="sm"
                            onclick={() => loadPage({ page: 1 })}
                            disabled={!currentPage?.has_prev}
                        >
                            First
                        </Button>
                        <Button
                            variant="outline"
                            size="sm"
                            onclick={() =>
                                loadPage({
                                    page: Math.max(
                                        1,
                                        (currentPage?.current_page || 1) - 1,
                                    ),
                                })}
                            disabled={!currentPage?.has_prev}
                        >
                            Previous
                        </Button>
                        <Button
                            variant="outline"
                            size="sm"
                            onclick={() =>
                                loadPage({
                                    page: Math.min(
                                        currentPage?.total_pages || 1,
                                        (currentPage?.current_page || 1) + 1,
                                    ),
                                })}
                            disabled={!currentPage?.has_next}
                        >
                            Next
                        </Button>
                        <Button
                            variant="outline"
                            size="sm"
                            onclick={() =>
                                loadPage({ page: currentPage?.total_pages || 1 })}
                            disabled={!currentPage?.has_next}
                        >
                            Last
                        </Button>
                    </div>
                {/snippet}
            </TableShell>
        </div>

        <div class="space-y-6">
            <div class="grid grid-cols-2 gap-4">
                <StatCard
                    label="Rows"
                    value={currentFile?.rowCount || currentPage?.total_rows || 0}
                    meta="Session total"
                    icon="table_rows"
                />
                <StatCard
                    label="Columns"
                    value={currentFile?.columnCount || currentSchema.length}
                    meta="Schema width"
                    icon="view_column"
                    tone="accent"
                />
                <StatCard
                    label="Dirty"
                    value={$csvDataStore.isDirty.get(currentFileId) ? "Yes" : "No"}
                    meta="Unsaved edits"
                    icon="edit_note"
                    tone="warn"
                    class="col-span-1"
                />
                <StatCard
                    label="Sort"
                    value={sortLabel()}
                    meta={`${activeFiltersCount} filters`}
                    icon="swap_vert"
                    tone="dark"
                    class="col-span-1"
                />
            </div>

            <Card
                eyebrow="Workspace"
                title="Dataset"
                subtitle="Switch the active backend session and review current workspace state."
            >
                {#snippet children()}
                    <Select
                        label="Dataset"
                        value={currentFileId || ""}
                        onchange={(event) =>
                            selectDataset(
                                (event.target as HTMLSelectElement).value,
                            )}
                    >
                        <option value="" disabled selected={!currentFileId}>
                            Select dataset
                        </option>
                        {#each files as file}
                            <option value={file.id}>{file.name}</option>
                        {/each}
                    </Select>
                {/snippet}
            </Card>

            <Card
                eyebrow="Query"
                title="Search, Sort, Pagination"
                subtitle="All query operations are executed server-side through the Rust backend."
            >
                {#snippet children()}
                    <Input
                        label="Global Search"
                        placeholder="Search every column..."
                        value={searchInput}
                        oninput={(event) =>
                            updateSearch(
                                (event.target as HTMLInputElement).value,
                            )}
                    />

                    <div class="grid grid-cols-2 gap-4">
                        <Select
                            label="Page Size"
                            value={String(currentQuery?.page_size || DEFAULT_PAGE_SIZE)}
                            onchange={(event) =>
                                loadPage({
                                    page: 1,
                                    page_size: Number(
                                        (
                                            event.target as HTMLSelectElement
                                        ).value,
                                    ),
                                })}
                        >
                            <option value="10">10</option>
                            <option value="25">25</option>
                            <option value="50">50</option>
                            <option value="100">100</option>
                        </Select>

                        <Select
                            label="Sort Column"
                            value={currentQuery?.sort?.column || ""}
                            onchange={(event) =>
                                updateSort(
                                    (
                                        event.target as HTMLSelectElement
                                    ).value,
                                    currentQuery?.sort?.direction || "asc",
                                )}
                        >
                            <option value="">None</option>
                            {#each currentSchema as column}
                                <option value={column.id}>{column.name}</option>
                            {/each}
                        </Select>
                    </div>

                    <Select
                        label="Sort Direction"
                        value={currentQuery?.sort?.direction || "asc"}
                        disabled={!currentQuery?.sort?.column}
                        onchange={(event) =>
                            updateSort(
                                currentQuery?.sort?.column || "",
                                (event.target as HTMLSelectElement).value,
                            )}
                    >
                        <option value="asc">Ascending</option>
                        <option value="desc">Descending</option>
                    </Select>

                    <div class="flex flex-wrap gap-3">
                        <Button
                            variant="outline"
                            size="sm"
                            onclick={clearQueryControls}
                            disabled={!searchInput && activeFiltersCount === 0 && !currentQuery?.sort}
                        >
                            Reset Query
                        </Button>
                    </div>
                {/snippet}
            </Card>

            <Card
                eyebrow="Column Tools"
                title={toolColumn ? toolColumn.name : "Column"}
                subtitle="Inspect schema metadata and apply filters for the selected column."
            >
                {#snippet children()}
                    {#if currentSchema.length === 0}
                        <EmptyState
                            title="No Schema Loaded"
                            description="Import a dataset to inspect columns and build filters."
                            icon="view_column"
                            class="min-h-[14rem]"
                        />
                    {:else if toolColumn}
                        <Select
                            label="Column"
                            value={toolColumnId || ""}
                            onchange={(event) =>
                                (toolColumnId = (
                                    event.target as HTMLSelectElement
                                ).value)}
                        >
                            {#each currentSchema as column}
                                <option value={column.id}>{column.name}</option>
                            {/each}
                        </Select>

                        <div class="grid grid-cols-2 gap-3 text-sm">
                            <div class="border border-slate-200 p-3">
                                <div class="text-[11px] uppercase tracking-[0.14em] font-black text-slate-500">
                                    Type
                                </div>
                                <div class="mt-1 text-slate-900">{toolColumn.data_type}</div>
                            </div>
                            <div class="border border-slate-200 p-3">
                                <div class="text-[11px] uppercase tracking-[0.14em] font-black text-slate-500">
                                    Unique
                                </div>
                                <div class="mt-1 text-slate-900">{toolColumn.unique_count}</div>
                            </div>
                            <div class="border border-slate-200 p-3">
                                <div class="text-[11px] uppercase tracking-[0.14em] font-black text-slate-500">
                                    Nullable
                                </div>
                                <div class="mt-1 text-slate-900">{toolColumn.nullable ? "Yes" : "No"}</div>
                            </div>
                            <div class="border border-slate-200 p-3">
                                <div class="text-[11px] uppercase tracking-[0.14em] font-black text-slate-500">
                                    Null %
                                </div>
                                <div class="mt-1 text-slate-900">
                                    {toolColumn.null_percentage.toFixed(1)}%
                                </div>
                            </div>
                        </div>

                        <div class="border border-slate-200 p-4 space-y-3">
                            <div class="flex items-center justify-between">
                                <div class="text-[11px] uppercase tracking-[0.14em] font-black text-slate-500">
                                    Filters
                                </div>
                                <div class="text-xs font-mono text-slate-500">
                                    {filterSummary(toolColumn.id)} active
                                </div>
                            </div>

                            {#if toolColumn.data_type === "number"}
                                <Input
                                    label="Exact"
                                    type="number"
                                    value={toolColumnFilterState.exact || ""}
                                    oninput={(event) =>
                                        updateFilter(
                                            toolColumn.id,
                                            "exact",
                                            (event.target as HTMLInputElement).value,
                                        )}
                                />
                                <div class="grid grid-cols-2 gap-3">
                                    <Input
                                        label="Min"
                                        type="number"
                                        value={toolColumnFilterState.min || ""}
                                        oninput={(event) =>
                                            updateFilter(
                                                toolColumn.id,
                                                "min",
                                                (event.target as HTMLInputElement).value,
                                            )}
                                    />
                                    <Input
                                        label="Max"
                                        type="number"
                                        value={toolColumnFilterState.max || ""}
                                        oninput={(event) =>
                                            updateFilter(
                                                toolColumn.id,
                                                "max",
                                                (event.target as HTMLInputElement).value,
                                            )}
                                    />
                                </div>
                            {:else if toolColumn.data_type === "boolean"}
                                <Select
                                    label="Boolean Filter"
                                    value={toolColumnFilterState.bool || ""}
                                    onchange={(event) =>
                                        updateFilter(
                                            toolColumn.id,
                                            "bool",
                                            (event.target as HTMLSelectElement).value,
                                        )}
                                >
                                    <option value="">Any</option>
                                    <option value="true">true</option>
                                    <option value="false">false</option>
                                </Select>
                            {:else if toolColumn.data_type === "date"}
                                <div class="grid grid-cols-2 gap-3">
                                    <Input
                                        label="From"
                                        type="date"
                                        value={toolColumnFilterState.from || ""}
                                        oninput={(event) =>
                                            updateFilter(
                                                toolColumn.id,
                                                "from",
                                                (event.target as HTMLInputElement).value,
                                            )}
                                    />
                                    <Input
                                        label="To"
                                        type="date"
                                        value={toolColumnFilterState.to || ""}
                                        oninput={(event) =>
                                            updateFilter(
                                                toolColumn.id,
                                                "to",
                                                (event.target as HTMLInputElement).value,
                                            )}
                                    />
                                </div>
                            {:else}
                                <Input
                                    label="Contains"
                                    value={toolColumnFilterState.value || ""}
                                    oninput={(event) =>
                                        updateFilter(
                                            toolColumn.id,
                                            "value",
                                            (event.target as HTMLInputElement).value,
                                        )}
                                />
                                <Input
                                    label="Exact"
                                    value={toolColumnFilterState.exact || ""}
                                    oninput={(event) =>
                                        updateFilter(
                                            toolColumn.id,
                                            "exact",
                                            (event.target as HTMLInputElement).value,
                                        )}
                                />
                            {/if}

                            {#if toolColumn.sample_values.length > 0}
                                <div>
                                    <div class="text-[11px] uppercase tracking-[0.14em] font-black text-slate-500 mb-2">
                                        Sample Values
                                    </div>
                                    <div class="flex flex-wrap gap-2">
                                        {#each toolColumn.sample_values as value}
                                            <span class="px-2 py-1 border border-slate-200 text-xs font-mono bg-slate-50">
                                                {value}
                                            </span>
                                        {/each}
                                    </div>
                                </div>
                            {/if}
                        </div>
                    {/if}
                {/snippet}
            </Card>

            <Card
                eyebrow="Cell Editor"
                title={activeColumn ? `${activeColumn.name}` : "Select A Cell"}
                subtitle="Cell edits are committed through the backend and reflected on the next page refresh."
            >
                {#snippet children()}
                    {#if !activeRow || !activeColumn}
                        <EmptyState
                            title="No Cell Selected"
                            description="Select a cell in the sheet to edit it here."
                            icon="edit_note"
                            class="min-h-[14rem]"
                        />
                    {:else}
                        <div class="grid grid-cols-2 gap-3 text-sm">
                            <div class="border border-slate-200 p-3">
                                <div class="text-[11px] uppercase tracking-[0.14em] font-black text-slate-500">
                                    Row
                                </div>
                                <div class="mt-1 font-mono text-slate-900">
                                    {activeRow.row_id}
                                </div>
                            </div>
                            <div class="border border-slate-200 p-3">
                                <div class="text-[11px] uppercase tracking-[0.14em] font-black text-slate-500">
                                    Column
                                </div>
                                <div class="mt-1 text-slate-900">{activeColumn.name}</div>
                            </div>
                        </div>

                        {#if activeColumn.data_type === "boolean"}
                            <Select label="Value" bind:value={editorValue}>
                                <option value="">Empty</option>
                                <option value="true">true</option>
                                <option value="false">false</option>
                            </Select>
                        {:else}
                            <Input
                                label="Value"
                                type={inputType(activeColumn)}
                                bind:value={editorValue}
                            />
                        {/if}

                        <div class="flex flex-wrap gap-3">
                            <Button
                                variant="primary"
                                onclick={saveSelectedCell}
                                disabled={!currentFileId}
                            >
                                <Icon name="save" />
                                Save Cell
                            </Button>
                            <Button
                                variant="outline"
                                onclick={resetEditorValue}
                                disabled={!currentFileId}
                            >
                                Reset
                            </Button>
                        </div>
                    {/if}
                {/snippet}
            </Card>

            <Card
                eyebrow="Add Row"
                title="Insert New Row"
                subtitle="Create a new row in the active backend session."
            >
                {#snippet children()}
                    {#if currentSchema.length === 0}
                        <EmptyState
                            title="No Dataset Ready"
                            description="Import a dataset before inserting rows."
                            icon="playlist_add"
                            class="min-h-[14rem]"
                        />
                    {:else}
                        <div class="max-h-[420px] overflow-y-auto pr-1 grid grid-cols-1 gap-4">
                            {#each currentSchema as column}
                                {#if column.data_type === "boolean"}
                                    <Select
                                        label={column.name}
                                        bind:value={newRowValues[column.id]}
                                    >
                                        <option value="">Empty</option>
                                        <option value="true">true</option>
                                        <option value="false">false</option>
                                    </Select>
                                {:else}
                                    <Input
                                        label={column.name}
                                        type={inputType(column)}
                                        bind:value={newRowValues[column.id]}
                                    />
                                {/if}
                            {/each}
                        </div>
                        <Button
                            variant="primary"
                            block={true}
                            onclick={addRow}
                            disabled={!currentFileId}
                        >
                            <Icon name="add" />
                            Insert Row
                        </Button>
                    {/if}
                {/snippet}
            </Card>
        </div>
    </div>
</div>

{#if loading}
    <div class="fixed inset-0 bg-slate-900/20 backdrop-blur-[1px] pointer-events-none"></div>
{/if}
