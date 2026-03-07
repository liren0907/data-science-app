<!-- ProgressIndicator component -->

<script>
  import { createEventDispatcher } from 'svelte';
  const dispatch = createEventDispatcher();

  export let isVisible = false;
  export let current = 0;
  export let total = 0;
  export let status = '';
  export let canCancel = true;

  $: percentage = total > 0 ? Math.round((current / total) * 100) : 0;
  $: isIndeterminate = total === 0;

  function handleCancel() {
    dispatch('cancel');
  }

  function formatProgress(current, total) {
    if (total === 0) return 'Processing...';
    return `${current.toLocaleString()} / ${total.toLocaleString()}`;
  }
</script>

{#if isVisible}
  <div class="fixed inset-0 bg-slate-900/80 flex items-center justify-center z-50 p-4 backdrop-none">
    <div class="bg-white border-2 border-slate-900 p-8 max-w-md w-full shadow-none relative">
      <!-- Decorative Corner -->
      <div class="absolute -top-1 -left-1 w-4 h-4 border-t-2 border-l-2 border-slate-900"></div>
      
      <!-- Header -->
      <div class="text-center mb-6">
        <div class="mx-auto w-16 h-16 bg-slate-50 border-2 border-slate-900 flex items-center justify-center mb-4">
          <svg class="w-8 h-8 text-slate-900 animate-spin" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15"></path>
          </svg>
        </div>
        <h3 class="text-sm font-black text-slate-900 uppercase tracking-widest italic">{status || 'System Processing'}</h3>
        <div class="mt-2 flex justify-center gap-1">
          <div class="w-1 h-1 bg-yellow-400"></div>
          <div class="w-1 h-1 bg-yellow-400 opacity-50"></div>
          <div class="w-1 h-1 bg-yellow-400 opacity-25"></div>
        </div>
      </div>

      <!-- Progress Bar -->
      <div class="mb-6">
        {#if isIndeterminate}
          <!-- Indeterminate progress bar -->
          <div class="w-full bg-slate-100 border-2 border-slate-900 h-6 overflow-hidden">
            <div class="h-full bg-slate-900 w-1/3 animate-scan"></div>
          </div>
        {:else}
          <!-- Determinate progress bar -->
          <div class="w-full bg-slate-100 border-2 border-slate-900 h-6 overflow-hidden p-1">
            <div 
              class="h-full bg-blue-500 transition-all duration-100 ease-linear"
              style="width: {percentage}%"
            ></div>
          </div>
          
          <!-- Progress text -->
          <div class="flex justify-between font-mono text-[10px] font-black uppercase text-slate-500 mt-2 tracking-tighter">
            <span>[LOAD: {formatProgress(current, total)}]</span>
            <span class="text-slate-900">{percentage}% COMPLETE</span>
          </div>
        {/if}
      </div>

      <!-- Stats -->
      {#if !isIndeterminate}
        <div class="grid grid-cols-2 gap-2 text-center font-mono text-[10px] mb-6 border-y-2 border-slate-100 py-4">
          <div>
            <div class="font-black text-slate-900 text-sm uppercase">[{current.toLocaleString()}]</div>
            <div class="text-slate-400 uppercase font-bold tracking-widest">Processed</div>
          </div>
          <div>
            <div class="font-black text-slate-900 text-sm uppercase">[{(total - current).toLocaleString()}]</div>
            <div class="text-slate-400 uppercase font-bold tracking-widest">Queue</div>
          </div>
        </div>
      {/if}

      <!-- Actions -->
      {#if canCancel}
        <div class="text-center">
          <button
            on:click={handleCancel}
            class="px-8 py-2 font-black uppercase italic tracking-widest text-sm text-slate-900 bg-yellow-400 border-2 border-slate-900 hover:bg-slate-900 hover:text-white transition-colors"
          >
            Abort Process
          </button>
        </div>
      {/if}
    </div>
  </div>
{/if}

<style>
  .animate-pulse {
    animation: pulse 2s cubic-bezier(0.4, 0, 0.6, 1) infinite;
  }
  
  @keyframes pulse {
    0%, 100% {
      opacity: 1;
    }
    50% {
      opacity: .5;
    }
  }
</style>
