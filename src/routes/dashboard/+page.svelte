<script lang="ts">
    import { goto } from "$app/navigation";
    import { invoke } from "@tauri-apps/api/core";

import Button from "$lib/components/ui/Button.svelte";
import Card from "$lib/components/ui/Card.svelte";
import EmptyState from "$lib/components/ui/EmptyState.svelte";
import Icon from "$lib/components/ui/Icon.svelte";
import SectionHeader from "$lib/components/ui/SectionHeader.svelte";
    import StatCard from "$lib/components/ui/StatCard.svelte";
    import TableShell from "$lib/components/ui/TableShell.svelte";
    import { csvDataActions, csvDataStore } from "$lib/stores/csvDataStore.js";

    interface FileInfo {
        id?: string;
        name: string;
        path: string;
        size: string | number;
        uploadedAt: string;
        rowCount?: number;
    }

    let files: FileInfo[] = [];
    let stats = {
        totalFiles: 0,
        totalRows: 0,
        lastActivity: "No activity yet",
    };

    $: {
        if ($csvDataStore && $csvDataStore.files) {
            files = $csvDataStore.files;
            stats.totalFiles = files.length;
            stats.totalRows = files.reduce(
                (count, file) => count + (file.rowCount || 0),
                0,
            );

            if (files.length > 0) {
                const lastFile = files[0];
                stats.lastActivity = `Loaded ${lastFile.name}`;
            }
        }
    }

    function navigateToTable() {
        goto("/table");
    }

    async function loadSampleData() {
        try {
            const result = await invoke("generate_sample_csv_and_load");
            csvDataActions.loadTableResult(result);
            goto(`/table?fileId=${result.file_id}`);
        } catch (error) {
            console.error("Failed to load sample data:", error);
            alert("Failed to load sample data: " + error);
        }
    }

    function compactSize(size: string | number) {
        if (typeof size === "number") return `${size}`;
        return size;
    }
</script>

<svelte:head>
    <title>Dashboard - Data Science App</title>
</svelte:head>

<div class="max-w-7xl mx-auto p-6 space-y-6">
    <div class="grid grid-cols-1 gap-4 auto-rows-min lg:grid-cols-12">
        <Card
            class="lg:col-span-12 bg-slate-900 text-white"
            bodyClass="p-5 md:p-6"
        >
            {#snippet children()}
                <SectionHeader
                    eyebrow="System Ready"
                    title="Data Control Center"
                    inverted={true}
                >
                    {#snippet actions()}
                        <Button variant="primary" size="lg" onclick={navigateToTable}>
                            <Icon name="table_view" />
                            Open Table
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
                </SectionHeader>
            {/snippet}
        </Card>

        <div class="lg:col-span-12 grid grid-cols-1 gap-4 md:grid-cols-3">
            <StatCard
                label="Last Activity"
                value={stats.lastActivity}
                meta="Most recent session change"
                icon="history"
                tone="warn"
                class="justify-between"
            />

            <StatCard
                label="Datasets"
                value={stats.totalFiles.toString().padStart(2, "0")}
                meta="Active units"
                icon="folder_open"
            />

            <StatCard
                label="Row Count"
                value={stats.totalRows > 1000 ? `${(stats.totalRows / 1000).toFixed(1)}k` : stats.totalRows}
                meta="Processed rows"
                icon="table_rows"
                tone="accent"
            />
        </div>

        <TableShell
            title="Inventory Matrix // Recent Datasets"
            eyebrow="Registry"
            subtitle="Quick access to the most recent datasets in the active session."
            class="lg:col-span-12"
        >
            {#snippet actions()}
                <Button
                    variant="ghost"
                    size="sm"
                    class="text-yellow-400 hover:bg-yellow-400 hover:text-slate-900"
                    onclick={navigateToTable}
                >
                    Access Registry
                </Button>
            {/snippet}

            {#snippet children()}
                {#if files.length === 0}
                    <EmptyState
                        title="No Data Units Detected In Buffer"
                        description="Import a CSV or generate sample data to populate the registry."
                        icon="dataset"
                    >
                        {#snippet actions()}
                            <Button variant="primary" onclick={loadSampleData}>
                                <Icon name="science" />
                                Sample Data
                            </Button>
                        {/snippet}
                    </EmptyState>
                {:else}
                    <div class="overflow-x-auto">
                        <table class="table w-full border-collapse">
                            <thead>
                                <tr class="bg-slate-50 text-slate-900 border-b border-slate-200">
                                    <th class="pl-6 py-3 text-left text-[11px] font-black uppercase tracking-[0.14em] italic">
                                        Unit ID / Name
                                    </th>
                                    <th class="py-3 text-center text-[11px] font-black uppercase tracking-[0.14em] italic">
                                        Data Mass
                                    </th>
                                    <th class="py-3 text-center text-[11px] font-black uppercase tracking-[0.14em] italic">
                                        Timestamp
                                    </th>
                                    <th class="pr-6 py-3 text-right text-[11px] font-black uppercase tracking-[0.14em] italic">
                                        Access
                                    </th>
                                </tr>
                            </thead>
                            <tbody>
                                {#each files.slice(0, 4) as file, i}
                                    <tr class="border-b border-slate-100 last:border-0 hover:bg-yellow-50/40 transition-colors">
                                        <td class="pl-6 py-4">
                                            <div class="flex items-center gap-4">
                                                <span class="font-mono text-xs text-slate-400">
                                                    [0{i + 1}]
                                                </span>
                                                <div class="w-10 h-10 border-2 border-slate-300 flex items-center justify-center font-mono font-black text-xs">
                                                    CSV
                                                </div>
                                                <div class="min-w-0">
                                                    <div class="font-black text-slate-900 uppercase tracking-tight italic truncate">
                                                        {file.name}
                                                    </div>
                                                    <div class="font-mono text-[10px] text-slate-500 truncate">
                                                        {file.path}
                                                    </div>
                                                </div>
                                            </div>
                                        </td>
                                        <td class="text-center">
                                            <span class="inline-flex border border-slate-200 bg-slate-50 px-2 py-1 text-xs font-mono text-slate-700">
                                                {compactSize(file.size || "UNK")}
                                            </span>
                                        </td>
                                        <td class="text-center whitespace-nowrap">
                                            <span class="font-mono text-[10px] text-slate-400">
                                                {new Date(file.uploadedAt).toISOString().split("T")[0]}
                                                {" // "}
                                                {new Date(file.uploadedAt).toTimeString().split(" ")[0]}
                                            </span>
                                        </td>
                                        <td class="pr-6 text-right">
                                            <Button
                                                variant="primary"
                                                size="sm"
                                                onclick={() =>
                                                    goto(
                                                        file.id
                                                            ? `/table?fileId=${file.id}`
                                                            : "/table",
                                                    )}
                                            >
                                                Execute
                                            </Button>
                                        </td>
                                    </tr>
                                {/each}
                            </tbody>
                        </table>
                    </div>
                {/if}
            {/snippet}
        </TableShell>
    </div>
</div>
