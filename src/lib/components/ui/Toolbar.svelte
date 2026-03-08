<script lang="ts">
    import type { Snippet } from "svelte";

    interface Props {
        class?: string;
        lead?: Snippet;
        actions?: Snippet;
    }

    let {
        class: className = "",
        lead,
        actions,
    }: Props = $props();
</script>

<div class={`ds-toolbar ${className}`.trim()}>
    <div class="ds-toolbar__lead">
        {@render lead?.()}
    </div>
    <div class="ds-toolbar__actions">
        {@render actions?.()}
    </div>
</div>

<style>
    .ds-toolbar {
        align-items: flex-end;
        display: flex;
        gap: 1rem;
        justify-content: space-between;
    }

    .ds-toolbar__lead,
    .ds-toolbar__actions {
        align-items: center;
        display: flex;
        flex-wrap: wrap;
        gap: 0.75rem;
    }

    .ds-toolbar__lead {
        flex: 1 1 auto;
        min-width: 0;
    }

    .ds-toolbar__actions {
        flex: 0 0 auto;
        justify-content: flex-end;
    }

    @media (max-width: 960px) {
        .ds-toolbar {
            align-items: stretch;
            flex-direction: column;
        }

        .ds-toolbar__actions {
            justify-content: flex-start;
        }
    }
</style>
