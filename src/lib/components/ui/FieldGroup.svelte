<script lang="ts">
    import type { Snippet } from "svelte";

    interface Props {
        label?: string;
        hint?: string;
        error?: string;
        forId?: string;
        class?: string;
        children: Snippet;
    }

    let {
        label,
        hint,
        error,
        forId,
        class: className = "",
        children,
    }: Props = $props();
</script>

<div class={`ds-field ${className}`.trim()}>
    {#if label}
        <label class="ds-field__label" for={forId}>
            {label}
        </label>
    {/if}

    <div class="ds-field__control">
        {@render children()}
    </div>

    {#if error}
        <p class="ds-field__error">{error}</p>
    {:else if hint}
        <p class="ds-field__hint">{hint}</p>
    {/if}
</div>

<style>
    .ds-field {
        display: flex;
        flex-direction: column;
        gap: 0.45rem;
    }

    .ds-field__label {
        color: #64748b;
        font-size: 0.72rem;
        font-weight: 900;
        letter-spacing: 0.14em;
        line-height: 1.1;
        text-transform: uppercase;
    }

    .ds-field__control {
        min-width: 0;
    }

    .ds-field__hint,
    .ds-field__error {
        font-size: 0.78rem;
        line-height: 1.35;
        margin: 0;
    }

    .ds-field__hint {
        color: #64748b;
    }

    .ds-field__error {
        color: #b91c1c;
        font-weight: 700;
    }
</style>
