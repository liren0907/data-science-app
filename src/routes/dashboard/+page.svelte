<script lang="ts">
    import { onMount } from "svelte";
    import { csvDataStore } from "$lib/stores/csvDataStore.js";
    import { goto } from "$app/navigation";
    import { invoke } from "@tauri-apps/api/core";
    import Button from "$lib/components/ui/Button.svelte";
    import Icon from "$lib/components/ui/Icon.svelte";
    import Card from "$lib/components/ui/Card.svelte";

    interface FileInfo {
        name: string;
        path: string;
        size: string;
        type: string;
        uploadedAt: string;
    }

    let files: FileInfo[] = [];
    let stats = {
        totalFiles: 0,
        totalRows: 0,
        lastActivity: "No activity yet",
    };

    // Subscribe to store updates
    $: {
        if ($csvDataStore && $csvDataStore.files) {
            files = $csvDataStore.files;
            stats.totalFiles = files.length;

            // Calculate total rows across all loaded files
            let rowCount = 0;
            if ($csvDataStore.parsedData) {
                $csvDataStore.parsedData.forEach((data) => {
                    if (data && Array.isArray(data)) {
                        rowCount += data.length;
                    }
                });
            }
            stats.totalRows = rowCount;

            if (files.length > 0) {
                // Find the most recently added file
                const lastFile = files[files.length - 1];
                stats.lastActivity = `Loaded ${lastFile.name}`;
            }
        }
    }

    function navigateToViz() {
        goto("/data-visualization");
    }

    async function loadSampleData() {
        try {
            // Generate sample CSV file
            const filePath = await invoke("generate_sample_csv");
            console.log("Sample file generated at:", filePath);

            // Read and load the CSV file
            const result = await invoke("read_csv_file", { filePath });

            // Add to store
            csvDataStore.update((store: any) => {
                const newFiles = [
                    ...store.files,
                    {
                        name: "Sample Data",
                        path: filePath,
                        size: "Sample",
                        type: "text/csv",
                        uploadedAt: new Date().toISOString(),
                    },
                ];

                const newParsedData = [...(store.parsedData || []), result.data];
                const newHeaders = [...(store.headers || []), result.headers];

                return {
                    ...store,
                    files: newFiles,
                    parsedData: newParsedData,
                    headers: newHeaders,
                };
            });

            // Navigate to visualization
            goto("/data-visualization");
        } catch (error) {
            console.error("Failed to load sample data:", error);
            alert("Failed to load sample data: " + error);
        }
    }

    function formatDate(date) {
        if (!date) return "-";
        return new Date(date).toLocaleString();
    }
</script>

<div class="p-6 max-w-7xl mx-auto space-y-6">
    <!-- Bento Grid Layout -->
    <div class="grid grid-cols-1 md:grid-cols-4 gap-4 auto-rows-min font-sans">
        
        <!-- Welcome & Primary Actions (Main Control Panel) -->
        <Card class="md:col-span-3 p-8 bg-slate-900 text-white border-2 border-slate-900 relative overflow-hidden group">
            <div class="relative z-10">
                <div class="flex items-center gap-2 mb-4">
                    <span class="font-mono text-xs tracking-widest text-yellow-500 font-bold uppercase">System Ready</span>
                </div>
                <h1 class="text-5xl font-black tracking-tighter mb-4 uppercase italic">
                    Data Control Center
                </h1>
                <p class="text-slate-300 text-lg max-w-xl mb-8 font-medium border-l-2 border-yellow-400 pl-4">
                    Active Session: {stats.totalFiles} Datasets // {stats.totalRows.toLocaleString()} Rows Detected. 
                    Initialize new analysis or load sample parameters.
                </p>
                <div class="flex gap-4">
                    <Button variant="primary" onclick={navigateToViz} class="px-8 py-3 text-lg font-black uppercase tracking-tighter italic">
                        <Icon name="add_chart" class="mr-2" />
                        New Analysis
                    </Button>
                    <Button variant="outline" onclick={loadSampleData} class="text-white border-white hover:bg-white hover:text-slate-900 px-8 py-3 text-lg font-black uppercase tracking-tighter italic">
                        <Icon name="science" class="mr-2" />
                        Sample Data
                    </Button>
                </div>
            </div>
        </Card>

        <!-- System Status Bento -->
        <Card class="bg-yellow-400 border-2 border-slate-900 flex flex-col justify-between p-6">
            <div>
                <div class="flex items-center gap-2 text-slate-900 mb-6 font-black uppercase tracking-tighter text-xs italic">
                    <Icon name="history" size="sm" />
                    Last Activity
                </div>
                <h3 class="text-xl font-black text-slate-900 leading-none uppercase italic break-words">
                    {stats.lastActivity}
                </h3>
            </div>
            <div class="mt-4 pt-4 border-t border-slate-900/20">
                <Button variant="ghost" size="sm" class="w-full text-slate-900 font-black uppercase tracking-tighter italic hover:bg-slate-900 hover:text-white" onclick={navigateToViz}>
                    System Workspace →
                </Button>
            </div>
        </Card>

        <!-- Stats Bento - Files -->
        <Card class="p-6 border-2 border-slate-900 group hover:bg-slate-50 transition-colors">
            <div class="flex flex-col h-full justify-between">
                <div class="flex items-center gap-2 text-slate-500 mb-4 font-bold uppercase tracking-tighter text-xs">
                    <Icon name="folder_open" size="sm" />
                    Datasets
                </div>
                <div>
                    <h3 class="text-6xl font-mono font-black text-slate-900 tracking-tighter">
                        {stats.totalFiles.toString().padStart(2, '0')}
                    </h3>
                    <p class="text-slate-500 font-black uppercase tracking-tighter text-xs mt-2">Active Units</p>
                </div>
            </div>
        </Card>

        <!-- Stats Bento - Rows -->
        <Card class="p-6 border-2 border-slate-900 group hover:bg-slate-50 transition-colors">
            <div class="flex flex-col h-full justify-between">
                <div class="flex items-center gap-2 text-slate-500 mb-4 font-bold uppercase tracking-tighter text-xs">
                    <Icon name="table_rows" size="sm" />
                    Row Count
                </div>
                <div>
                    <h3 class="text-5xl font-mono font-black text-slate-900 tracking-tighter">
                        {stats.totalRows > 1000 ? (stats.totalRows / 1000).toFixed(1) + 'k' : stats.totalRows}
                    </h3>
                    <p class="text-slate-500 font-black uppercase tracking-tighter text-xs mt-2 italic">Processed Rows</p>
                </div>
            </div>
        </Card>

        <!-- Pro Tip Bento -->
        <Card class="bg-slate-50 border-2 border-slate-200 shadow-none flex flex-col justify-center p-6 relative overflow-hidden">
            <div class="absolute top-0 left-0 w-1 h-full bg-yellow-400"></div>
            <Icon name="lightbulb" class="text-slate-500 mb-2" size="sm" />
            <p class="text-xs font-black text-slate-500 uppercase tracking-widest mb-1">Recommendation</p>
            <p class="text-sm text-slate-700 font-bold leading-tight uppercase">
                Ensure CSVs have clear headers for optimal detection.
            </p>
        </Card>

        <!-- System Message Bento -->
        <Card class="bg-blue-600 border-2 border-slate-900 flex flex-col justify-center p-6 text-white relative">
            <Icon name="info" class="text-white mb-2" size="sm" />
            <p class="text-xs font-black uppercase tracking-widest mb-1">Status</p>
            <p class="text-sm font-black uppercase italic leading-none">
                All Systems Operational
            </p>
        </Card>

        <!-- Recent Datasets - Technical Table Section -->
        <Card class="md:col-span-4 p-0 overflow-hidden border-2 border-slate-900 bg-white">
            <div class="p-4 border-b-2 border-slate-900 flex justify-between items-center bg-slate-900 text-white">
                <div class="flex items-center gap-3">
                    <h3 class="text-sm font-black uppercase tracking-widest italic">Inventory Matrix // Recent Datasets</h3>
                </div>
                <div class="flex items-center gap-4">
                    <Button variant="ghost" size="sm" class="text-yellow-400 font-black uppercase tracking-tighter text-xs italic hover:bg-yellow-400 hover:text-slate-900 p-1 px-2" onclick={navigateToViz}>
                        Access All Registry
                    </Button>
                </div>
            </div>

            {#if files.length === 0}
                <div class="p-20 text-center text-slate-300 bg-[radial-gradient(#e2e8f0_1px,transparent_1px)] bg-[size:20px_20px]">
                    <Icon name="dataset" size={64} class="mb-4 opacity-10 mx-auto" />
                    <p class="text-sm font-black uppercase tracking-widest italic">No Data Units Detected in Buffer</p>
                </div>
            {:else}
                <div class="overflow-x-auto">
                    <table class="table w-full border-collapse">
                        <thead>
                            <tr class="bg-slate-50 text-slate-900 border-b-2 border-slate-900">
                                <th class="pl-6 py-3 font-black uppercase tracking-tighter text-xs italic">Unit ID / Name</th>
                                <th class="py-3 font-black uppercase tracking-tighter text-xs italic text-center">Data Mass</th>
                                <th class="py-3 font-black uppercase tracking-tighter text-xs italic text-center">Timestamp</th>
                                <th class="pr-6 py-3 font-black uppercase tracking-tighter text-xs italic text-right">Access</th>
                            </tr>
                        </thead>
                        <tbody>
                            {#each files.slice(0, 4) as file, i}
                                <tr class="hover:bg-yellow-50/50 transition-colors border-b border-slate-100 last:border-0 group">
                                    <td class="pl-6 py-4">
                                        <div class="flex items-center gap-4">
                                            <span class="font-mono text-xs text-slate-400 group-hover:text-yellow-600 transition-colors">[0{i+1}]</span>
                                            <div class="w-10 h-10 border-2 border-slate-300 flex items-center justify-center font-mono font-black text-xs group-hover:border-slate-900 transition-colors">
                                                CSV
                                            </div>
                                            <div class="flex flex-col">
                                                <span class="font-black text-slate-900 uppercase tracking-tighter italic">{file.name}</span>
                                                <span class="font-mono text-[10px] text-slate-500 tracking-tighter">{file.path.slice(-30)}...</span>
                                            </div>
                                        </div>
                                    </td>
                                    <td class="text-center">
                                        <span class="font-mono text-xs font-bold text-slate-600 bg-slate-100 px-2 py-1 rounded tracking-tighter">
                                            {file.size || "UNK"}
                                        </span>
                                    </td>
                                    <td class="text-center whitespace-nowrap">
                                        <span class="font-mono text-[10px] text-slate-400">
                                            {new Date(file.uploadedAt).toISOString().split('T')[0]} // {new Date(file.uploadedAt).toTimeString().split(' ')[0]}
                                        </span>
                                    </td>
                                    <td class="pr-6 text-right">
                                        <Button variant="primary" size="sm" class="px-4 font-black uppercase tracking-tighter text-xs italic" onclick={navigateToViz}>
                                            Execute
                                        </Button>
                                    </td>
                                </tr>
                            {/each}
                        </tbody>
                    </table>
                </div>
            {/if}
        </Card>
    </div>
</div>
