<script lang="ts">
    import type { Snippet } from "svelte";

    interface Props {
        eyebrow?: string;
        title: string;
        description?: string;
        inverted?: boolean;
        class?: string;
        actions?: Snippet;
    }

    let {
        eyebrow,
        title,
        description,
        inverted = false,
        class: className = "",
        actions,
    }: Props = $props();
</script>

<div class={`ds-section-header ${inverted ? "ds-section-header--inverted" : ""} ${className}`.trim()}>
    <div class="ds-section-header__copy">
        {#if eyebrow}
            <div class="ds-section-header__eyebrow">{eyebrow}</div>
        {/if}
        <h1 class="ds-section-header__title">{title}</h1>
        {#if description}
            <p class="ds-section-header__description">{description}</p>
        {/if}
    </div>
    {#if actions}
        <div class="ds-section-header__actions">
            {@render actions()}
        </div>
    {/if}
</div>

<style>
    .ds-section-header {
        align-items: flex-end;
        display: flex;
        gap: 1.5rem;
        justify-content: space-between;
    }

    .ds-section-header__copy {
        display: flex;
        flex: 1 1 auto;
        flex-direction: column;
        gap: 0.55rem;
        min-width: 0;
    }

    .ds-section-header__eyebrow {
        color: #eab308;
        font-size: var(--ds-header-eyebrow-size);
        font-weight: 900;
        letter-spacing: 0.2em;
        line-height: 1;
        text-transform: uppercase;
    }

    .ds-section-header__title {
        color: #0f172a;
        font-size: clamp(2.25rem, 4vw, var(--ds-title-size));
        font-style: italic;
        font-weight: 900;
        letter-spacing: -0.05em;
        line-height: 0.92;
        margin: 0;
        text-transform: uppercase;
    }

    .ds-section-header__description {
        color: #475569;
        font-size: var(--ds-subtitle-size);
        line-height: 1.5;
        margin: 0;
        max-width: 42rem;
    }

    .ds-section-header__actions {
        align-items: center;
        display: flex;
        flex: 0 0 auto;
        gap: 0.75rem;
    }

    .ds-section-header--inverted .ds-section-header__title,
    .ds-section-header--inverted .ds-section-header__description {
        color: #ffffff;
    }

    .ds-section-header--inverted .ds-section-header__description {
        color: #cbd5e1;
    }

    @media (max-width: 960px) {
        .ds-section-header {
            align-items: flex-start;
            flex-direction: column;
        }

        .ds-section-header__actions {
            flex-wrap: wrap;
        }
    }
</style>
