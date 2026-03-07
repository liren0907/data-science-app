<script lang="ts">
    import { onMount, type Snippet } from "svelte";

    interface Props {
        id: string;
        open?: boolean;
        title?: string;
        size?: "sm" | "md" | "lg" | "xl" | "full";
        onClose?: () => void;
        children: Snippet;
        actions?: Snippet;
    }

    let {
        id,
        open = $bindable(false),
        title,
        size = "md",
        onClose,
        children,
        actions
    }: Props = $props();

    let dialogElement: HTMLDialogElement;

    $effect(() => {
        if (open) {
            dialogElement?.showModal();
        } else {
            dialogElement?.close();
        }
    });

    function handleClose() {
        open = false;
        onClose?.();
    }

    const sizeClasses = {
        sm: "max-w-sm",
        md: "max-w-md",
        lg: "max-w-2xl",
        xl: "max-w-4xl",
        full: "max-w-full m-4"
    };
</script>

<dialog 
    id={id} 
    bind:this={dialogElement} 
    class="modal modal-bottom sm:modal-middle"
    onclose={handleClose}
>
    <div class="modal-box p-0 bg-white rounded-lg shadow-none overflow-hidden border-2 border-slate-900 {sizeClasses[size]}">
        {#if title}
            <div class="px-6 py-3 border-b-2 border-slate-900 flex items-center justify-between bg-slate-900 text-white sticky top-0 z-10">
                <div class="flex items-center gap-2">
                    <div class="w-2 h-2 bg-yellow-400"></div>
                    <h3 class="text-sm font-black uppercase tracking-widest italic">{title}</h3>
                </div>
                <form method="dialog">
                    <button class="text-white hover:text-yellow-400 font-bold">✕</button>
                </form>
            </div>
        {/if}
        
        <div class="p-6">
            {@render children()}
        </div>

        {#if actions}
            <div class="px-6 py-4 bg-slate-50 border-t-2 border-slate-900 flex justify-end gap-3">
                {@render actions()}
            </div>
        {/if}
    </div>
    <form method="dialog" class="modal-backdrop">
        <button>close</button>
    </form>
</dialog>
