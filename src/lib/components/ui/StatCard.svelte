<script lang="ts">
    import Icon from "$lib/components/ui/Icon.svelte";

    interface Props {
        label: string;
        value: string | number;
        meta?: string;
        icon?: string;
        tone?: "default" | "dark" | "accent" | "warn" | "info";
        valueStyle?: "auto" | "number" | "text";
        class?: string;
    }

    let {
        label,
        value,
        meta,
        icon,
        tone = "default",
        valueStyle = "auto",
        class: className = "",
    }: Props = $props();

    const toneClasses = {
        default: "ds-stat-card--default",
        dark: "ds-stat-card--dark",
        accent: "ds-stat-card--accent",
        warn: "ds-stat-card--warn",
        info: "ds-stat-card--info",
    };

    function looksNumeric(input: string | number) {
        if (typeof input === "number") return true;
        const normalized = input.trim();
        return /^-?[\d,.]+(?:\.\d+)?(?:[kKmMbB%])?$/.test(normalized);
    }

    const resolvedValueStyle = $derived(
        valueStyle === "auto" ? (looksNumeric(value) ? "number" : "text") : valueStyle,
    );
    const valueClass = $derived(
        resolvedValueStyle === "number"
            ? "ds-stat-card__value--number"
            : "ds-stat-card__value--text",
    );
</script>

<div class={`ds-stat-card ${toneClasses[tone]} ${className}`.trim()}>
    <div class="ds-stat-card__top">
        <div class="ds-stat-card__label">{label}</div>
        {#if icon}
            <Icon name={icon} size="sm" />
        {/if}
    </div>
    <div class={`ds-stat-card__value ${valueClass}`.trim()}>{value}</div>
    {#if meta}
        <div class="ds-stat-card__meta">{meta}</div>
    {/if}
</div>

<style>
    .ds-stat-card {
        border: var(--ds-border-width) solid #0f172a;
        border-radius: var(--ds-radius);
        display: flex;
        flex-direction: column;
        gap: 0.8rem;
        min-height: 100%;
        padding: var(--ds-panel-padding);
    }

    .ds-stat-card__top {
        align-items: center;
        color: inherit;
        display: flex;
        gap: 0.6rem;
        justify-content: space-between;
    }

    .ds-stat-card__label {
        font-size: 0.72rem;
        font-style: italic;
        font-weight: 900;
        letter-spacing: 0.14em;
        line-height: 1.1;
        text-transform: uppercase;
    }

    .ds-stat-card__value {
        font-weight: 900;
        min-width: 0;
    }

    .ds-stat-card__value--number {
        font-family: var(--font-mono);
        font-size: clamp(1.6rem, 3vw, 3rem);
        letter-spacing: -0.07em;
        line-height: 0.96;
        overflow-wrap: anywhere;
        word-break: break-word;
    }

    .ds-stat-card__value--text {
        display: -webkit-box;
        font-family: var(--font-body);
        font-size: clamp(1.05rem, 1.6vw, 1.55rem);
        font-style: italic;
        letter-spacing: -0.03em;
        line-height: 1.12;
        overflow: hidden;
        overflow-wrap: anywhere;
        text-transform: uppercase;
        -webkit-box-orient: vertical;
        -webkit-line-clamp: 3;
        word-break: break-word;
    }

    .ds-stat-card__meta {
        font-size: 0.76rem;
        font-weight: 900;
        letter-spacing: 0.12em;
        line-height: 1.2;
        text-transform: uppercase;
    }

    .ds-stat-card--default {
        background: #ffffff;
        color: #0f172a;
    }

    .ds-stat-card--dark {
        background: #0f172a;
        color: #ffffff;
    }

    .ds-stat-card--accent {
        background: #f8fafc;
        color: #0f172a;
    }

    .ds-stat-card--warn {
        background: #facc15;
        color: #0f172a;
    }

    .ds-stat-card--info {
        background: #2563eb;
        color: #ffffff;
    }
</style>
