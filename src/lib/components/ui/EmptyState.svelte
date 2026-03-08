<script lang="ts">
    import type { Snippet } from "svelte";
    import Icon from "$lib/components/ui/Icon.svelte";

    interface Props {
        title: string;
        description?: string;
        icon?: string;
        class?: string;
        actions?: Snippet;
    }

    let {
        title,
        description,
        icon = "dataset",
        class: className = "",
        actions,
    }: Props = $props();
</script>

<div class={`ds-empty-state ${className}`.trim()}>
    <div class="ds-empty-state__icon">
        <Icon name={icon} size={56} />
    </div>
    <div class="ds-empty-state__title">{title}</div>
    {#if description}
        <p class="ds-empty-state__description">{description}</p>
    {/if}
    {#if actions}
        <div class="ds-empty-state__actions">
            {@render actions()}
        </div>
    {/if}
</div>

<style>
    .ds-empty-state {
        align-items: center;
        color: #64748b;
        display: flex;
        flex-direction: column;
        gap: 0.9rem;
        justify-content: center;
        min-height: 18rem;
        padding: var(--ds-panel-padding-lg);
        text-align: center;
    }

    .ds-empty-state__icon {
        color: #cbd5e1;
    }

    .ds-empty-state__title {
        color: #0f172a;
        font-size: 0.86rem;
        font-style: italic;
        font-weight: 900;
        letter-spacing: 0.14em;
        line-height: 1.2;
        text-transform: uppercase;
    }

    .ds-empty-state__description {
        color: #64748b;
        line-height: 1.55;
        margin: 0;
        max-width: 32rem;
    }

    .ds-empty-state__actions {
        display: flex;
        flex-wrap: wrap;
        gap: 0.75rem;
        justify-content: center;
    }
</style>
