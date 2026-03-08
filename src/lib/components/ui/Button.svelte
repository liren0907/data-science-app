<script lang="ts">
    import { type HTMLButtonAttributes } from "svelte/elements";

    interface Props extends HTMLButtonAttributes {
        variant?: "primary" | "secondary" | "accent" | "ghost" | "link" | "outline" | "error" | "warning" | "success" | "info";
        size?: "xs" | "sm" | "md" | "lg";
        loading?: boolean;
        circle?: boolean;
        square?: boolean;
        block?: boolean;
        active?: boolean;
    }

    let {
        variant = "primary",
        size = "md",
        loading = false,
        circle = false,
        square = false,
        block = false,
        active = false,
        class: className = "",
        children,
        ...rest
    }: Props = $props();

    const variantClasses = {
        primary: "ds-button--primary",
        secondary: "ds-button--secondary",
        accent: "ds-button--accent",
        ghost: "ds-button--ghost",
        link: "ds-button--link",
        outline: "ds-button--outline",
        error: "ds-button--error",
        warning: "ds-button--warning",
        success: "ds-button--success",
        info: "ds-button--info"
    };

    const sizeClasses = {
        xs: "ds-button--xs",
        sm: "ds-button--sm",
        md: "ds-button--md",
        lg: "ds-button--lg"
    };

    let combinedClasses = $derived([
        "ds-button",
        variantClasses[variant] || "",
        sizeClasses[size] || "",
        circle ? "ds-button--circle" : "",
        square ? "ds-button--square" : "",
        block ? "ds-button--block" : "",
        active ? "ds-button--active" : "",
        className
    ].filter(Boolean).join(" "));
</script>

<button 
    class={combinedClasses} 
    disabled={loading || rest.disabled} 
    {...rest}
>
    {#if loading}
        <span class="loading loading-spinner loading-xs"></span>
    {/if}
    {@render children?.()}
</button>

<style>
    .ds-button {
        align-items: center;
        background: #0f172a;
        border: var(--ds-border-width) solid #0f172a;
        border-radius: var(--ds-radius);
        color: #ffffff;
        cursor: pointer;
        display: inline-flex;
        font-family: var(--font-body);
        font-size: 0.84rem;
        font-style: normal;
        font-weight: 900;
        gap: var(--ds-control-gap);
        justify-content: center;
        letter-spacing: 0.08em;
        line-height: 1;
        min-height: var(--ds-control-height);
        padding: 0.72rem var(--ds-control-padding-x);
        text-align: center;
        text-decoration: none;
        text-transform: uppercase;
        transition: background-color 120ms ease, color 120ms ease, border-color 120ms ease, opacity 120ms ease;
        user-select: none;
        vertical-align: middle;
        white-space: nowrap;
    }

    .ds-button:hover:not(:disabled) {
        background: #eab308;
        border-color: #0f172a;
        color: #0f172a;
    }

    .ds-button:disabled {
        cursor: not-allowed;
        opacity: 0.45;
    }

    .ds-button--block {
        display: inline-flex;
        width: 100%;
    }

    .ds-button--xs {
        min-height: 2.1rem;
        padding: 0.45rem 0.7rem;
    }

    .ds-button--sm {
        min-height: var(--ds-control-height-sm);
        padding: 0.58rem var(--ds-control-padding-x-sm);
    }

    .ds-button--md {
        min-height: var(--ds-control-height);
    }

    .ds-button--lg {
        font-size: 0.95rem;
        min-height: var(--ds-control-height-lg);
        padding: 0.85rem var(--ds-control-padding-x-lg);
    }

    .ds-button--circle,
    .ds-button--square {
        padding-left: 0;
        padding-right: 0;
        width: var(--ds-control-height);
    }

    .ds-button--circle {
        border-radius: 999px;
    }

    .ds-button--outline {
        background: #ffffff;
        color: #0f172a;
    }

    .ds-button--outline:hover:not(:disabled) {
        background: #0f172a;
        color: #ffffff;
    }

    .ds-button--ghost {
        background: transparent;
        border-color: transparent;
        color: inherit;
    }

    .ds-button--ghost:hover:not(:disabled) {
        background: #0f172a;
        border-color: #0f172a;
        color: #ffffff;
    }

    .ds-button--link {
        background: transparent;
        border-color: transparent;
        color: #0f172a;
        padding-left: 0;
        padding-right: 0;
        text-decoration: underline;
        text-underline-offset: 0.16em;
    }

    .ds-button--link:hover:not(:disabled) {
        background: transparent;
        border-color: transparent;
        color: #ca8a04;
    }

    .ds-button--secondary {
        background: #ffffff;
        color: #0f172a;
    }

    .ds-button--secondary:hover:not(:disabled) {
        background: #f8fafc;
        color: #0f172a;
    }

    .ds-button--accent {
        background: #2563eb;
        border-color: #0f172a;
        color: #ffffff;
    }

    .ds-button--accent:hover:not(:disabled) {
        background: #0f172a;
        color: #ffffff;
    }

    .ds-button--error {
        background: #b91c1c;
        border-color: #7f1d1d;
        color: #ffffff;
    }

    .ds-button--warning {
        background: #f59e0b;
        border-color: #0f172a;
        color: #0f172a;
    }

    .ds-button--success {
        background: #15803d;
        border-color: #14532d;
        color: #ffffff;
    }

    .ds-button--info {
        background: #1d4ed8;
        border-color: #1e3a8a;
        color: #ffffff;
    }

    .ds-button--active {
        background: #eab308;
        color: #0f172a;
    }

    button.ds-button :global(.material-symbols-outlined),
    button.ds-button :global(.material-symbols-rounded),
    button.ds-button :global(.material-symbols-sharp) {
        font-size: 1.1em;
        line-height: 1;
    }
</style>
