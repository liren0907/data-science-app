<!-- VideoInfoModal component -->

<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import Modal from '../ui/Modal.svelte';
  import Button from '../ui/Button.svelte';
  
  const dispatch = createEventDispatcher();

  export let videoMetadata: any = null;
  export let isVisible = false;

  interface LoadingStrategy {
    type: string;
    label: string;
    description: string;
    icon: string;
    value?: number;
  }

  let selectedStrategy: LoadingStrategy = {
    type: 'first_n',
    label: 'Quick Preview',
    description: 'Load first 20 frames for quick preview',
    icon: '⚡',
    value: 20
  };

  const strategies: LoadingStrategy[] = [
    {
      type: 'first_n',
      label: 'Quick Preview',
      description: 'Load first 20 frames for quick preview',
      icon: '⚡',
      value: 20
    },
    {
      type: 'all_frames',
      label: 'Load All Frames',
      description: 'Load complete video (may use significant memory)',
      icon: '📹'
    },
    {
      type: 'every_nth',
      label: 'Smart Sampling',
      description: 'Load every 10th frame for efficient analysis',
      icon: '🎯',
      value: 10
    },
    {
      type: 'key_frames',
      label: 'Key Frames Only',
      description: 'Extract important frames automatically',
      icon: '🔑'
    }
  ];

  function handleStrategySelect(strategy: LoadingStrategy) {
    selectedStrategy = strategy;
  }

  function handleConfirm() {
    dispatch('confirm', selectedStrategy);
    isVisible = false;
  }

  function handleCancel() {
    dispatch('cancel');
    isVisible = false;
  }

  function formatFileSize(bytes: number): string {
    const mb = bytes / (1024 * 1024);
    return mb > 1024 ? `${(mb / 1024).toFixed(1)} GB` : `${mb.toFixed(1)} MB`;
  }

  function getMemoryWarning(strategy: LoadingStrategy): string {
    if (!videoMetadata) return '';
    
    const baseMb = videoMetadata.estimated_memory_mb || 0;
    
    switch (strategy.type) {
      case 'all_frames':
        return baseMb > 500 ? '⚠️ High memory usage expected' : '';
      case 'first_n':
        return '';
      case 'every_nth':
        const sampledMb = baseMb / (strategy.value || 10);
        return sampledMb > 200 ? '⚠️ Moderate memory usage' : '';
      default:
        return '';
    }
  }
</script>

<Modal 
  id="video-info-modal" 
  bind:open={isVisible} 
  title="Video Analysis Complete"
  size="xl"
  onClose={handleCancel}
>
  <div class="grid grid-cols-1 lg:grid-cols-2 gap-8">
    <!-- Video Info Panel -->
    <div class="space-y-6">
      <div class="border-2 border-slate-900 p-4 bg-slate-50">
        <h3 class="text-[10px] font-black uppercase tracking-[0.2em] text-slate-400 mb-4 border-b-2 border-slate-200 pb-2">V_METADATA_STREAM</h3>
        
        <!-- Thumbnail -->
        {#if videoMetadata.thumbnail}
          <div class="mb-6 relative">
            <img 
              src="data:image/jpeg;base64,{videoMetadata.thumbnail}" 
              alt="Video thumbnail"
              class="border-2 border-slate-900 relative z-10"
            />
            <div class="absolute -bottom-1 -right-1 w-full h-full bg-slate-900 translate-x-1 translate-y-1"></div>
          </div>
        {/if}

        <!-- Metadata Grid -->
        <div class="grid grid-cols-2 gap-4">
          <div class="space-y-4">
            <div>
              <span class="text-[9px] font-black text-slate-400 uppercase tracking-widest">SIG_DUR</span>
              <div class="font-mono text-sm font-black text-slate-900 uppercase">[{videoMetadata.duration_formatted}]</div>
            </div>
            <div>
              <span class="text-[9px] font-black text-slate-400 uppercase tracking-widest">SIG_RES</span>
              <div class="font-mono text-sm font-black text-slate-900 uppercase">[{videoMetadata.resolution}]</div>
            </div>
            <div>
              <span class="text-[9px] font-black text-slate-400 uppercase tracking-widest">SIG_FPS</span>
              <div class="font-mono text-sm font-black text-slate-900 uppercase">[{videoMetadata.fps.toFixed(1)}]</div>
            </div>
          </div>
          <div class="space-y-4">
            <div>
              <span class="text-[9px] font-black text-slate-400 uppercase tracking-widest">SIG_FRAMES</span>
              <div class="font-mono text-sm font-black text-slate-900 uppercase">[{videoMetadata.frame_count.toLocaleString()}]</div>
            </div>
            <div>
              <span class="text-[9px] font-black text-slate-400 uppercase tracking-widest">SIG_SIZE</span>
              <div class="font-mono text-sm font-black text-slate-900 uppercase">[{formatFileSize(videoMetadata.file_size_bytes)}]</div>
            </div>
            <div>
              <span class="text-[9px] font-black text-slate-400 uppercase tracking-widest">MEM_EST</span>
              <div class="font-mono text-sm font-black text-slate-900 uppercase">[{videoMetadata.estimated_memory_mb.toFixed(0)} MB]</div>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Loading Strategy Panel -->
    <div class="space-y-6">
      <div>
        <h3 class="text-xs font-black uppercase tracking-widest text-slate-900 mb-4 italic">Analysis_Strategy</h3>
        
        <div class="space-y-2">
          {#each strategies as strategy}
            <button
              class="w-full text-left p-4 border-2 transition-all {
                selectedStrategy.type === strategy.type 
                  ? 'border-slate-900 bg-yellow-400 translate-x-1 translate-y-1 shadow-none' 
                  : 'border-slate-200 bg-white hover:border-slate-900'
              }"
              on:click={() => handleStrategySelect(strategy)}
            >
              <div class="flex items-start space-x-3">
                <span class="text-xl grayscale">{strategy.icon}</span>
                <div class="flex-1">
                  <div class="text-[10px] font-black uppercase tracking-widest {selectedStrategy.type === strategy.type ? 'text-slate-900' : 'text-slate-900'}">{strategy.label}</div>
                  <div class="text-[9px] font-bold uppercase text-slate-500 mt-1">{strategy.description}</div>
                  
                  <!-- Memory Warning -->
                  {#if getMemoryWarning(strategy)}
                    <div class="text-[9px] font-black text-red-600 mt-1 uppercase italic underline decoration-2">
                      {getMemoryWarning(strategy)}
                    </div>
                  {/if}
                </div>
              </div>
            </button>
          {/each}
        </div>
      </div>

      <!-- Estimated Results -->
      <div class="bg-slate-900 p-4 border-2 border-slate-900 text-white font-mono text-[9px]">
        <h4 class="font-black text-yellow-400 mb-2 uppercase tracking-[0.2em]">Proc_Forecast</h4>
        <div class="space-y-1 opacity-80 uppercase font-bold">
          {#if selectedStrategy.type === 'all_frames'}
            <div>> LOAD_FRAMES: {videoMetadata.frame_count.toLocaleString()}</div>
            <div>> MEM_LOAD: ~{videoMetadata.estimated_memory_mb.toFixed(0)} MB</div>
          {:else if selectedStrategy.type === 'first_n'}
            <div>> LOAD_FRAMES: {Math.min(selectedStrategy.value || 20, videoMetadata.frame_count)}</div>
            <div>> MEM_LOAD: ~{((selectedStrategy.value || 20) / videoMetadata.frame_count * videoMetadata.estimated_memory_mb).toFixed(0)} MB</div>
          {:else if selectedStrategy.type === 'every_nth'}
            <div>> LOAD_FRAMES: ~{Math.ceil(videoMetadata.frame_count / (selectedStrategy.value || 10)).toLocaleString()}</div>
            <div>> MEM_LOAD: ~{(videoMetadata.estimated_memory_mb / (selectedStrategy.value || 10)).toFixed(0)} MB</div>
          {:else if selectedStrategy.type === 'key_frames'}
            <div>> LOAD_FRAMES: ~{Math.ceil(videoMetadata.frame_count / 30).toLocaleString()}</div>
            <div>> MEM_LOAD: ~{(videoMetadata.estimated_memory_mb / 30).toFixed(0)} MB</div>
          {/if}
        </div>
      </div>
    </div>
  </div>

  {#snippet actions()}
    <Button variant="ghost" onclick={handleCancel} class="border-2 border-slate-900 font-black uppercase italic rounded-none px-6">
      Abort
    </Button>
    <Button variant="primary" onclick={handleConfirm} class="bg-slate-900 text-white border-2 border-slate-900 font-black uppercase italic rounded-none px-8 hover:bg-yellow-400 hover:text-slate-900">
      Execute Sequence
    </Button>
  {/snippet}
</Modal>
