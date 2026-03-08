<script lang="ts">
    import type { HTMLInputAttributes } from "svelte/elements";
    import FieldGroup from "$lib/components/ui/FieldGroup.svelte";

    interface Props extends Omit<HTMLInputAttributes, "size" | "value"> {
        label?: string;
        hint?: string;
        error?: string;
        size?: "sm" | "md" | "lg";
        value?: string;
        class?: string;
    }

    let {
        label,
        hint,
        error,
        size = "md",
        value = $bindable(""),
        class: className = "",
        id,
        type = "text",
        ...rest
    }: Props = $props();

    const sizeClasses = {
        sm: "ds-input--sm",
        md: "ds-input--md",
        lg: "ds-input--lg",
    };
    const fieldId = $derived(id ?? undefined);
</script>

<FieldGroup label={label} hint={hint} error={error} forId={fieldId}>
    <input
        bind:value
        {id}
        {type}
        class={`ds-input ${sizeClasses[size]} ${className}`.trim()}
        {...rest}
    />
</FieldGroup>

<style>
    .ds-input {
        background: #ffffff;
        border: var(--ds-border-width) solid #0f172a;
        border-radius: var(--ds-radius);
        color: #0f172a;
        font-family: var(--font-body);
        font-size: 0.92rem;
        line-height: 1.2;
        min-height: var(--ds-control-height);
        padding: 0.68rem var(--ds-control-padding-x);
        width: 100%;
    }

    .ds-input::placeholder {
        color: #94a3b8;
    }

    .ds-input:focus {
        border-color: #eab308;
        box-shadow: 0 0 0 2px rgba(234, 179, 8, 0.12);
        outline: none;
    }

    .ds-input:disabled {
        background: #f8fafc;
        color: #94a3b8;
        cursor: not-allowed;
    }

    .ds-input--sm {
        min-height: var(--ds-control-height-sm);
        padding: 0.55rem var(--ds-control-padding-x-sm);
    }

    .ds-input--md {
        min-height: var(--ds-control-height);
    }

    .ds-input--lg {
        min-height: var(--ds-control-height-lg);
        padding: 0.82rem var(--ds-control-padding-x-lg);
    }
</style>
