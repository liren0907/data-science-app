<script lang="ts">
  import { createEventDispatcher } from 'svelte';

  export let frameCount = 0;
  export let currentIndex = 0;
  export let isPlaying = false; // Control play/pause state from parent

  const dispatch = createEventDispatcher();

  let timelineEl: HTMLElement;
  let isDragging = false;

  // Reactive calculations
  $: progress = frameCount > 1 ? (currentIndex / (frameCount - 1)) * 100 : 0;

  // --- Event Handlers ---

  function handleMouseDown(event: MouseEvent) {
    if (event.button !== 0) return; // Only main button
    isDragging = true;
    updateFrameFromEvent(event);
    
    window.addEventListener('mousemove', handleMouseMove);
    window.addEventListener('mouseup', handleMouseUp);
  }

  function handleMouseMove(event: MouseEvent) {
    if (isDragging) {
      updateFrameFromEvent(event);
    }
  }

  function handleMouseUp(event: MouseEvent) {
    if (event.button !== 0) return;
    isDragging = false;
    window.removeEventListener('mousemove', handleMouseMove);
    window.removeEventListener('mouseup', handleMouseUp);
  }

  function updateFrameFromEvent(event: MouseEvent) {
    if (!timelineEl) return;
    const bounds = timelineEl.getBoundingClientRect();
    const x = event.clientX - bounds.left;
    const width = bounds.width;
    
    // Clamp the position between 0 and width
    const clampedX = Math.max(0, Math.min(x, width));
    
    const targetFrame = Math.round((clampedX / width) * (frameCount - 1));

    if (targetFrame !== currentIndex) {
      dispatch('seek', { frame: targetFrame });
    }
  }

  function togglePlay() {
    dispatch('togglePlay');
  }

  function restart() {
    dispatch('restart');
  }

  function formatTime(frame: number, frameRate = 30) {
    if (frameCount <= 0) return "00:00.000";
    const totalSeconds = frame / frameRate;
    const minutes = Math.floor(totalSeconds / 60);
    const seconds = Math.floor(totalSeconds % 60);
    const milliseconds = Math.round((totalSeconds - (minutes * 60) - seconds) * 1000);
    return `${String(minutes).padStart(2, '0')}:${String(seconds).padStart(2, '0')}.${String(milliseconds).padStart(3, '0')}`;
  }
</script>

<div class="w-full bg-slate-900 text-white border-2 border-slate-900 p-4 flex flex-col space-y-4 select-none relative">
  <!-- Decorative corner -->
  <div class="absolute -top-1 -right-1 w-2 h-2 bg-yellow-400"></div>

  <!-- Top Bar: Controls and Time -->
  <div class="flex justify-between items-center px-1">
    <div class="flex items-center space-x-4">
      <button
        on:click={restart}
        class="w-10 h-10 flex items-center justify-center border-2 border-white hover:bg-yellow-400 hover:text-slate-900 hover:border-slate-900 transition-all active:translate-y-0.5"
        aria-label="Restart"
      >
        <svg class="w-5 h-5" fill="currentColor" viewBox="0 0 20 20">
          <path d="M14 4h2v12h-2V4zm-2 6l-9-6v12l9-6z"/>
        </svg>
      </button>
      <button 
        on:click={togglePlay}
        class="w-10 h-10 flex items-center justify-center border-2 border-white hover:bg-yellow-400 hover:text-slate-900 hover:border-slate-900 transition-all active:translate-y-0.5"
        aria-label={isPlaying ? 'Pause' : 'Play'}
      >
        <svg class="w-5 h-5" fill="currentColor" viewBox="0 0 20 20">
          {#if isPlaying}
            <path d="M6 4h3v12H6V4zm5 0h3v12h-3V4z"/>
          {:else}
            <path d="M6 4l10 6-10 6V4z"/>
          {/if}
        </svg>
      </button>
      <div class="font-mono text-xs tracking-tighter flex flex-col">
        <span class="text-yellow-400 font-black">TIME_INDEX</span>
        <div class="flex gap-1 items-baseline">
          <span class="text-base font-black">{formatTime(currentIndex)}</span>
          <span class="text-slate-500">/ {formatTime(frameCount > 0 ? frameCount - 1 : 0)}</span>
        </div>
      </div>
    </div>
    
    <div class="font-mono text-[10px] text-slate-400 text-right uppercase font-bold">
      <div class="text-white">FRAME_COORD</div>
      {currentIndex} // {frameCount > 0 ? frameCount - 1 : 0}
    </div>
  </div>

  <!-- Timeline Bar -->
  <div 
    class="w-full h-8 relative cursor-pointer group"
    bind:this={timelineEl}
    on:mousedown={handleMouseDown}
  >
    <!-- Grid markers -->
    <div class="absolute inset-0 flex justify-between px-1 pointer-events-none opacity-20">
        {#each Array(10) as _}
            <div class="w-px h-full bg-white"></div>
        {/each}
    </div>

    <!-- Background Bar -->
    <div class="absolute top-1/2 -translate-y-1/2 w-full h-4 bg-slate-700 border border-slate-600"></div>
    
    <!-- Progress Bar -->
    <div 
      class="absolute top-1/2 -translate-y-1/2 h-4 bg-blue-500 border border-blue-400 transition-all duration-75"
      style="width: {progress}%;"
    ></div>

    <!-- Playhead Handle -->
    <div 
      class="absolute top-1/2 -translate-y-1/2 w-2 h-8 bg-yellow-400 border-2 border-slate-900 z-10"
      style="left: {progress}%; transform: translate(-50%, -50%);"
    >
        <div class="w-full h-px bg-slate-900 mt-2"></div>
        <div class="w-full h-px bg-slate-900 mt-2"></div>
    </div>
  </div>
</div> 