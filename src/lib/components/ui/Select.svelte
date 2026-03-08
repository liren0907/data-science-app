<script lang="ts">
    import type { HTMLSelectAttributes } from "svelte/elements";
    import type { Snippet } from "svelte";
    import FieldGroup from "$lib/components/ui/FieldGroup.svelte";

    interface Props extends Omit<HTMLSelectAttributes, "size" | "value"> {
        label?: string;
        hint?: string;
        error?: string;
        size?: "sm" | "md" | "lg";
        value?: string;
        class?: string;
        children: Snippet;
    }

    let {
        label,
        hint,
        error,
        size = "md",
        value = $bindable(""),
        class: className = "",
        id,
        children,
        ...rest
    }: Props = $props();

    const sizeClasses = {
        sm: "ds-select--sm",
        md: "ds-select--md",
        lg: "ds-select--lg",
    };
    const fieldId = $derived(id ?? undefined);
</script>

<FieldGroup label={label} hint={hint} error={error} forId={fieldId}>
    <div class="ds-select__wrap">
        <select
            bind:value
            {id}
            class={`ds-select ${sizeClasses[size]} ${className}`.trim()}
            {...rest}
        >
            {@render children()}
        </select>
    </div>
</FieldGroup>

<style>
    .ds-select__wrap {
        position: relative;
    }

    .ds-select {
        appearance: none;
        background: #ffffff;
        background-image:
            linear-gradient(45deg, transparent 50%, #0f172a 50%),
            linear-gradient(135deg, #0f172a 50%, transparent 50%);
        background-position:
            calc(100% - 18px) calc(50% - 3px),
            calc(100% - 12px) calc(50% - 3px);
        background-repeat: no-repeat;
        background-size: 6px 6px, 6px 6px;
        border: var(--ds-border-width) solid #0f172a;
        border-radius: var(--ds-radius);
        color: #0f172a;
        font-family: var(--font-body);
        font-size: 0.92rem;
        line-height: 1.2;
        min-height: var(--ds-control-height);
        padding: 0.68rem 2.4rem 0.68rem var(--ds-control-padding-x);
        width: 100%;
    }

    .ds-select:focus {
        border-color: #eab308;
        box-shadow: 0 0 0 2px rgba(234, 179, 8, 0.12);
        outline: none;
    }

    .ds-select:disabled {
        background-color: #f8fafc;
        color: #94a3b8;
        cursor: not-allowed;
    }

    .ds-select--sm {
        min-height: var(--ds-control-height-sm);
        padding-left: var(--ds-control-padding-x-sm);
    }

    .ds-select--md {
        min-height: var(--ds-control-height);
    }

    .ds-select--lg {
        min-height: var(--ds-control-height-lg);
        padding-left: var(--ds-control-padding-x-lg);
    }
</style>
