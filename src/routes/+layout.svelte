<script>
	import "../app.css";
	import Sidebar from "$lib/components/Sidebar.svelte";
</script>

<div class="drawer lg:drawer-open h-screen w-screen overflow-hidden">
	<input id="my-drawer-2" type="checkbox" class="drawer-toggle" />
	<div
		class="drawer-content flex flex-col items-center bg-base-100 h-full overflow-hidden"
	>
		<!-- Page content here -->
		<div class="w-full h-16 bg-white border-b-2 border-slate-900 lg:hidden shrink-0 flex items-center px-4 gap-4 z-40">
			<div class="flex-none">
				<label for="my-drawer-2" class="w-10 h-10 flex items-center justify-center bg-yellow-400 border-2 border-slate-900 cursor-pointer hover:bg-slate-900 hover:text-white transition-colors">
					<svg
						xmlns="http://www.w3.org/2000/svg"
						fill="none"
						viewBox="0 0 24 24"
						class="inline-block w-6 h-6 stroke-current font-bold"
						><path
							stroke-linecap="round"
							stroke-linejoin="round"
							stroke-width="3"
							d="M4 6h16M4 12h16M4 18h16"
						></path></svg
					>
				</label>
			</div>
			<div class="flex-1">
				<a href="/" class="text-sm font-black uppercase tracking-[0.2em] text-slate-900 italic">Data Science App <span class="text-yellow-500">_v2.0</span></a>
			</div>
		</div>

		<main class="w-full flex-1 p-4 overflow-y-auto relative">
			<slot />
		</main>
	</div>

	<div class="drawer-side z-50">
		<label for="my-drawer-2" class="drawer-overlay"></label>
		<Sidebar />
	</div>
</div>

<style>
	/* Fix for Vite parsing issue */
</style>
