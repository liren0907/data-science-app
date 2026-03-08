<script lang="ts">
    interface Props {
        title?: string;
        eyebrow?: string;
        subtitle?: string;
        bordered?: boolean;
        compact?: boolean;
        shadow?: "none" | "sm" | "md" | "lg" | "xl";
        class?: string;
        children: import('svelte').Snippet;
        actions?: import('svelte').Snippet;
        figure?: import('svelte').Snippet;
        footer?: import('svelte').Snippet;
        headerClass?: string;
        bodyClass?: string;
        footerClass?: string;
    }

    let {
        title,
        eyebrow,
        subtitle,
        bordered = true,
        compact = false,
        shadow = "md",
        class: className = "",
        children,
        actions,
        figure,
        footer,
        headerClass = "",
        bodyClass = "",
        footerClass = "",
    }: Props = $props();

    const shadowClasses = {
        none: "",
        sm: "shadow-sm",
        md: "shadow-md",
        lg: "shadow-lg",
        xl: "shadow-xl"
    };

    let combinedClasses = $derived([
        "ds-card",
        !className.includes('bg-') ? "bg-white" : "",
        bordered ? "" : "ds-card--unbordered",
        compact ? "ds-card--compact" : "",
        className
    ].filter(Boolean).join(" "));
</script>

<div class={combinedClasses}>
    {#if figure}
        <figure>
            {@render figure()}
        </figure>
    {/if}
    {#if title || eyebrow || subtitle || actions}
        <div class={`ds-card__header ${headerClass}`.trim()}>
            <div class="ds-card__heading">
                {#if eyebrow}
                    <div class="ds-card__eyebrow">{eyebrow}</div>
                {/if}
                {#if title}
                    <h2 class="ds-card__title">
                        {title}
                    </h2>
                {/if}
                {#if subtitle}
                    <p class="ds-card__subtitle">{subtitle}</p>
                {/if}
            </div>
            {#if actions}
                <div class="ds-card__actions">
                    {@render actions()}
                </div>
            {/if}
        </div>
    {/if}

    <div class={`ds-card__body ${bodyClass}`.trim()}>
        {#if !title && !eyebrow && !subtitle}
            <!-- No-op: body-only card -->
        {/if}
        {@render children()}
    </div>
    {#if footer}
        <div class={`ds-card__footer ${footerClass}`.trim()}>
            {@render footer()}
        </div>
    {/if}
</div>

<style>
    .ds-card {
        background: #ffffff;
        border: var(--ds-border-width) solid #0f172a;
        border-radius: var(--ds-radius);
        display: flex;
        flex-direction: column;
        overflow: hidden;
        transition: background-color 120ms ease, border-color 120ms ease;
    }

    .ds-card--unbordered {
        border-color: transparent;
    }

    .ds-card__header {
        align-items: flex-start;
        border-bottom: 1px solid #e2e8f0;
        display: flex;
        gap: 1rem;
        justify-content: space-between;
        padding: 1.1rem var(--ds-panel-padding);
    }

    .ds-card__heading {
        display: flex;
        flex: 1 1 auto;
        flex-direction: column;
        gap: 0.32rem;
        min-width: 0;
    }

    .ds-card__eyebrow {
        color: #64748b;
        font-size: 0.72rem;
        font-style: italic;
        font-weight: 900;
        letter-spacing: 0.16em;
        line-height: 1;
        text-transform: uppercase;
    }

    .ds-card__title {
        color: #0f172a;
        font-size: 1rem;
        font-weight: 900;
        letter-spacing: -0.03em;
        line-height: 1.05;
        margin: 0;
        text-transform: uppercase;
    }

    .ds-card__subtitle {
        color: #475569;
        font-size: 0.92rem;
        line-height: 1.45;
        margin: 0;
    }

    .ds-card__actions {
        align-items: center;
        display: flex;
        flex: 0 0 auto;
        gap: 0.75rem;
    }

    .ds-card__body {
        display: flex;
        flex: 1 1 auto;
        flex-direction: column;
        gap: var(--ds-panel-gap);
        padding: var(--ds-panel-padding);
    }

    .ds-card--compact .ds-card__body {
        padding: 1rem 1.1rem;
    }

    .ds-card__footer {
        align-items: center;
        border-top: 1px solid #e2e8f0;
        display: flex;
        gap: 0.75rem;
        justify-content: space-between;
        padding: 1rem var(--ds-panel-padding);
    }
</style>
