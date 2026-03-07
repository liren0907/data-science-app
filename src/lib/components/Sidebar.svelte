<script lang="ts">
    import { page } from "$app/stores";
    import { sidebarExpanded } from "$lib/stores/appStore.js";
    import Icon from "./ui/Icon.svelte";
    import Button from "./ui/Button.svelte";

    const menuItems = [
        { href: "/dashboard", label: "Dashboard", icon: "dashboard" },
        { href: "/table", label: "Table Workspace", icon: "table_view" },
        {
            href: "/data-visualization",
            label: "Data Visualization",
            icon: "analytics",
        },
    ];

    function toggleSidebar() {
        sidebarExpanded.update((v) => !v);
    }
</script>

<aside
    class="relative h-full transition-all duration-200 flex flex-col border-r-2 border-slate-900 z-50 bg-white"
    class:w-64={$sidebarExpanded}
    class:w-20={!$sidebarExpanded}
>
    <!-- Header -->
    <div
        class="flex items-center h-16 transition-all duration-200 border-b-2 border-slate-900 bg-slate-900 text-white
        {$sidebarExpanded ? 'justify-between px-4' : 'justify-center'}"
    >
        {#if $sidebarExpanded}
            <div class="flex items-center gap-2 overflow-hidden">
                <h2 class="font-black text-sm tracking-widest uppercase italic truncate">
                    Inferencer Registry
                </h2>
            </div>
        {/if}

        <button
            class="text-white hover:text-yellow-400 p-1"
            onclick={toggleSidebar}
            title={$sidebarExpanded ? "Collapse sidebar" : "Expand sidebar"}
        >
            <Icon 
                name={$sidebarExpanded ? "menu_open" : "menu"} 
                size="md" 
            />
        </button>
    </div>

    <!-- Menu -->
    <nav class="flex-1 py-4 overflow-y-auto custom-scrollbar">
        <ul class="flex flex-col gap-1 px-2">
            {#each menuItems as item}
                {@const isActive = $page.url.pathname === item.href}
                <li>
                    <a
                        href={item.href}
                        class="flex items-center gap-3 px-3 py-3 transition-colors duration-100 group border-2
                        {isActive
                            ? 'bg-yellow-400 border-slate-900 text-slate-900 font-black italic uppercase italic tracking-tighter'
                            : 'border-transparent text-slate-600 hover:bg-slate-50 hover:text-slate-900'}"
                        title={!$sidebarExpanded ? item.label : ""}
                    >
                        <Icon 
                            name={item.icon} 
                            class="flex-shrink-0 {isActive
                                ? 'text-slate-900'
                                : 'text-slate-400 group-hover:text-slate-900'}"
                        />

                        {#if $sidebarExpanded}
                            <span class="whitespace-nowrap text-xs tracking-widest font-black uppercase italic">
                                {item.label}
                            </span>
                        {/if}
                    </a>
                </li>
            {/each}
        </ul>
    </nav>
</aside>

<style>
    /* Smooth width transition spring effect */
    .ease-spring {
        transition-timing-function: cubic-bezier(0.175, 0.885, 0.32, 1.275);
    }

    /* Custom Scrollbar */
    .custom-scrollbar::-webkit-scrollbar {
        width: 4px;
    }
    .custom-scrollbar::-webkit-scrollbar-track {
        background: transparent;
    }
    .custom-scrollbar::-webkit-scrollbar-thumb {
        background: rgba(148, 163, 184, 0);
        border-radius: 10px;
    }
    .custom-scrollbar:hover::-webkit-scrollbar-thumb {
        background: rgba(148, 163, 184, 0.3);
    }
</style>
