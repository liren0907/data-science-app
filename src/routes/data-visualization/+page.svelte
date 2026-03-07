<script lang="ts">
    import PlotlyDemo from "$lib/components/data-visualization/PlotlyDemo.svelte";
    import D3Demo from "$lib/components/data-visualization/D3Demo.svelte";

    // Tab state
    let activeTab = "plotly"; // 'plotly' or 'd3'

    // Sample data that works for both libraries
    const sampleData = {
        // Business metrics for Plotly
        business: {
            months: [
                "Jan",
                "Feb",
                "Mar",
                "Apr",
                "May",
                "Jun",
                "Jul",
                "Aug",
                "Sep",
                "Oct",
                "Nov",
                "Dec",
            ],
            revenue: [
                8500, 9200, 10100, 11800, 13500, 14200, 15800, 16500, 17200,
                18900, 19800, 21200,
            ],
            orders: [
                185, 202, 223, 261, 298, 312, 348, 363, 379, 416, 436, 468,
            ],
            categories: [
                "Electronics",
                "Clothing",
                "Books",
                "Home & Garden",
                "Sports",
            ],
            sales: [45200, 32100, 15800, 28900, 19600],
            regions: [
                "North America",
                "Europe",
                "Asia Pacific",
                "Latin America",
                "Middle East",
            ],
            percentages: [35, 28, 22, 10, 5],
        },

        // Scientific/technical data for D3
        scientific: {
            categories: ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J"],
            values: [23, 45, 67, 34, 89, 56, 78, 90, 43, 65],
            xValues: [
                1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 15, 18, 22, 25, 28, 32, 35,
                38, 42,
            ],
            yValues: [
                10, 15, 23, 28, 35, 42, 38, 45, 52, 48, 55, 58, 62, 65, 68, 70,
                72, 75, 78, 80,
            ],
            bubbleData: [
                { x: 10, y: 20, r: 5, category: "Type A" },
                { x: 15, y: 25, r: 8, category: "Type B" },
                { x: 20, y: 30, r: 12, category: "Type C" },
                { x: 25, y: 35, r: 6, category: "Type A" },
                { x: 30, y: 40, r: 10, category: "Type B" },
                { x: 35, y: 45, r: 15, category: "Type C" },
                { x: 40, y: 50, r: 7, category: "Type A" },
                { x: 45, y: 55, r: 9, category: "Type B" },
            ],
        },
    };

    // Handle tab switching
    function switchTab(tab: string) {
        activeTab = tab;
    }
</script>

<svelte:head>
    <title>Data Visualization - AI Surveillance System</title>
</svelte:head>

<div class="p-6 max-w-7xl mx-auto space-y-8 font-sans">
    <!-- Page Header: Control Center Style -->
    <div class="flex flex-col md:flex-row md:items-end justify-between gap-6 border-b-2 border-slate-900 pb-6 relative">
        <div class="absolute -top-2 -left-2 text-[10px] font-mono text-slate-400 select-none">[SEC:02 // VIZ_KERNEL]</div>
        
        <div class="space-y-1">
            <h1 class="text-4xl font-black text-slate-900 tracking-tighter uppercase italic">
                Data <span class="text-yellow-500">Visualization</span>
            </h1>
            <div class="flex items-center gap-3 text-[10px] font-mono uppercase tracking-widest text-slate-500">
                <span class="bg-slate-900 text-white px-1.5 py-0.5">Live_Feed</span>
                <span class="w-1.5 h-1.5 bg-emerald-500 animate-pulse"></span>
                <span>System_Stable_0xf72</span>
            </div>
        </div>

        <!-- Industrial State Switches -->
        <div class="flex bg-slate-200 border-2 border-slate-900 p-1 self-start md:self-auto">
            <button
                class="px-6 py-2 text-xs font-bold uppercase tracking-widest transition-all duration-100
                   {activeTab === 'plotly'
                    ? 'bg-yellow-400 text-slate-900'
                    : 'text-slate-500 hover:bg-slate-300'}"
                on:click={() => switchTab("plotly")}
            >
                Biz_Analytics
            </button>
            <button
                class="px-6 py-2 text-xs font-bold uppercase tracking-widest border-l-2 border-slate-900 transition-all duration-100
                   {activeTab === 'd3'
                    ? 'bg-yellow-400 text-slate-900'
                    : 'text-slate-500 hover:bg-slate-300'}"
                on:click={() => switchTab("d3")}
            >
                Sci_Research
            </button>
        </div>
    </div>

    <!-- Main Content Area: Rigid Matrix Container -->
    <div class="bg-white border-2 border-slate-900 relative min-h-[600px] p-8 overflow-hidden">
        <!-- Background Grid Decoration -->
        <div class="absolute inset-0 pointer-events-none opacity-[0.03]" 
             style="background-image: radial-gradient(#0f172a 1px, transparent 1px); background-size: 20px 20px;"></div>
        
        <div class="relative z-10">
            {#if activeTab === "plotly"}
                <PlotlyDemo
                    businessData={sampleData.business}
                    isActive={activeTab === "plotly"}
                />
            {:else if activeTab === "d3"}
                <D3Demo
                    scientificData={sampleData.scientific}
                    isActive={activeTab === "d3"}
                    businessData={sampleData.business}
                />
            {/if}
        </div>
        
        <!-- Corner Decorations -->
        <div class="absolute top-0 right-0 w-8 h-8 border-r-2 border-t-2 border-slate-900/10"></div>
        <div class="absolute bottom-0 left-0 w-8 h-8 border-l-2 border-b-2 border-slate-900/10"></div>
    </div>
</div>
