<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import { open } from '@tauri-apps/plugin-dialog';

  const dispatch = createEventDispatcher();

  let modelPath: string | null = null;
  let device = 'CPU';
  let confidenceThreshold = 0.5;
  let nmsThreshold = 0.45;

  function handleChange() {
    if (!modelPath) return; // Don't dispatch if model path is not set

    dispatch('configChange', {
      model_path: modelPath,
      device,
      confidence_threshold: confidenceThreshold,
      nms_threshold: nmsThreshold,
    });
  }

  async function selectModelFile() {
    try {
      const selected = await open({
        title: 'Select an OpenVINO AI Model',
        multiple: false,
        filters: [{ name: 'OpenVINO Model', extensions: ['xml'] }]
      });
      if (typeof selected === 'string') {
        modelPath = selected;
        handleChange(); // Dispatch change after selecting a file
      }
    } catch (e) {
      console.error('Error selecting model file:', e);
    }
  }
</script>

<div class="w-full h-auto bg-white p-6 border-2 border-slate-900 space-y-6 shadow-none">
  <div class="flex items-center gap-2 mb-4">
    <div class="w-1 h-3 bg-yellow-400"></div>
    <h2 class="text-xs font-black uppercase tracking-[0.2em] italic text-slate-900">Config: Inference</h2>
  </div>
  
  <!-- AI Model -->
  <div class="space-y-1">
    <label class="block text-[10px] font-black text-slate-400 uppercase tracking-widest">Target_Model_Blob</label>
    <button on:click={selectModelFile} class="w-full p-3 border-2 border-slate-900 text-left text-xs font-mono font-bold text-slate-900 hover:bg-slate-50 transition-colors uppercase truncate">
      {modelPath ? modelPath.split(/[\\/]/).pop() : '[NULL] SELECT_XML_MODEL'}
    </button>
  </div>

  <!-- Device -->
  <div class="space-y-1">
    <label for="device" class="block text-[10px] font-black text-slate-400 uppercase tracking-widest">Compute_Unit</label>
    <select id="device" bind:value={device} on:change={handleChange} class="w-full p-3 border-2 border-slate-900 bg-white font-mono text-xs font-black uppercase focus:ring-0 outline-none">
      <option>CPU</option>
      <option>GPU</option>
    </select>
  </div>

  <!-- Confidence -->
  <div class="space-y-4">
    <div class="flex justify-between items-baseline">
        <label for="confidence" class="block text-[10px] font-black text-slate-400 uppercase tracking-widest">
          Conf_Thresh
        </label>
        <span class="font-mono text-xs font-black text-yellow-600 bg-yellow-50 px-2 border border-yellow-200">
            {confidenceThreshold.toFixed(2)}
        </span>
    </div>
    <input 
      id="confidence" 
      type="range" 
      bind:value={confidenceThreshold} 
      on:change={handleChange}
      min="0.1" 
      max="1" 
      step="0.05" 
      class="w-full h-2 bg-slate-200 appearance-none cursor-pointer accent-slate-900"
    />
  </div>

</div> 