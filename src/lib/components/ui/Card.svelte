<script lang="ts">
    interface Props {
        title?: string;
        bordered?: boolean;
        compact?: boolean;
        shadow?: "none" | "sm" | "md" | "lg" | "xl";
        class?: string;
        children: import('svelte').Snippet;
        actions?: import('svelte').Snippet;
        figure?: import('svelte').Snippet;
    }

    let {
        title,
        bordered = true,
        compact = false,
        shadow = "md",
        class: className = "",
        children,
        actions,
        figure
    }: Props = $props();

    const shadowClasses = {
        none: "",
        sm: "shadow-sm",
        md: "shadow-md",
        lg: "shadow-lg",
        xl: "shadow-xl"
    };

    let combinedClasses = $derived([
        "card border-2 border-slate-900 transition-colors duration-200 rounded-none",
        !className.includes('bg-') ? "bg-white" : "",
        compact ? "card-compact" : "",
        className
    ].filter(Boolean).join(" "));
</script>

<div class={combinedClasses}>
    {#if figure}
        <figure>
            {@render figure()}
        </figure>
    {/if}
    <div class="card-body">
        {#if title}
            <h2 class="card-title font-bold text-slate-800 tracking-tight">
                {title}
            </h2>
        {/if}
        {@render children()}
        {#if actions}
            <div class="card-actions justify-end mt-4">
                {@render actions()}
            </div>
        {/if}
    </div>
</div>
