<script lang="ts">
    import type { Snippet } from "svelte";

    interface Props {
        title?: string;
        subtitle?: string;
        eyebrow?: string;
        class?: string;
        bodyClass?: string;
        children: Snippet;
        actions?: Snippet;
        footer?: Snippet;
    }

    let {
        title,
        subtitle,
        eyebrow,
        class: className = "",
        bodyClass = "",
        children,
        actions,
        footer,
    }: Props = $props();
</script>

<div class={`ds-table-shell ${className}`.trim()}>
    {#if title || subtitle || eyebrow || actions}
        <div class="ds-table-shell__header">
            <div class="ds-table-shell__heading">
                {#if eyebrow}
                    <div class="ds-table-shell__eyebrow">{eyebrow}</div>
                {/if}
                {#if title}
                    <div class="ds-table-shell__title">{title}</div>
                {/if}
                {#if subtitle}
                    <div class="ds-table-shell__subtitle">{subtitle}</div>
                {/if}
            </div>
            {#if actions}
                <div class="ds-table-shell__actions">
                    {@render actions()}
                </div>
            {/if}
        </div>
    {/if}

    <div class={`ds-table-shell__body ${bodyClass}`.trim()}>
        {@render children()}
    </div>

    {#if footer}
        <div class="ds-table-shell__footer">
            {@render footer()}
        </div>
    {/if}
</div>

<style>
    .ds-table-shell {
        background: #ffffff;
        border: var(--ds-border-width) solid #0f172a;
        border-radius: var(--ds-radius);
        overflow: hidden;
    }

    .ds-table-shell__header,
    .ds-table-shell__footer {
        align-items: center;
        display: flex;
        gap: 1rem;
        justify-content: space-between;
        padding: 1rem var(--ds-panel-padding);
    }

    .ds-table-shell__header {
        background: #0f172a;
        color: #ffffff;
    }

    .ds-table-shell__footer {
        background: #ffffff;
        border-top: 1px solid #e2e8f0;
    }

    .ds-table-shell__heading {
        display: flex;
        flex-direction: column;
        gap: 0.25rem;
        min-width: 0;
    }

    .ds-table-shell__eyebrow {
        color: #facc15;
        font-size: 0.7rem;
        font-style: italic;
        font-weight: 900;
        letter-spacing: 0.16em;
        text-transform: uppercase;
    }

    .ds-table-shell__title {
        font-size: 0.86rem;
        font-style: italic;
        font-weight: 900;
        letter-spacing: 0.14em;
        line-height: 1.1;
        text-transform: uppercase;
    }

    .ds-table-shell__subtitle {
        color: #cbd5e1;
        font-size: 0.88rem;
        line-height: 1.35;
    }

    .ds-table-shell__actions {
        align-items: center;
        display: flex;
        flex-wrap: wrap;
        gap: 0.75rem;
        justify-content: flex-end;
    }

    .ds-table-shell__body {
        background: #ffffff;
    }

    @media (max-width: 960px) {
        .ds-table-shell__header,
        .ds-table-shell__footer {
            align-items: flex-start;
            flex-direction: column;
        }

        .ds-table-shell__actions {
            justify-content: flex-start;
        }
    }
</style>
