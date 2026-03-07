<script lang="ts">
	import { onMount } from "svelte";
	// @ts-ignore - Plotly.js types are complex, using any for now
	import Plotly from "plotly.js/dist/plotly.min.js";

	export let businessData: any;
	export let isActive: boolean;

	// Plotly.js state
	let plotlyChartsLoaded = false;
	let plotlyChartContainer: HTMLElement;

	// Dashboard metrics - computed from business data
	$: dashboardMetrics = businessData
		? {
				totalRevenue: businessData.revenue.reduce(
					(a: number, b: number) => a + b,
					0,
				),
				totalOrders: businessData.orders.reduce(
					(a: number, b: number) => a + b,
					0,
				),
				avgOrderValue: Math.round(
					businessData.revenue.reduce(
						(a: number, b: number) => a + b,
						0,
					) /
						businessData.orders.reduce(
							(a: number, b: number) => a + b,
							0,
						),
				),
				conversionRate: 3.24,
			}
		: {
				totalRevenue: 0,
				totalOrders: 0,
				avgOrderValue: 0,
				conversionRate: 0,
			};

	// Initialize Plotly charts when component mounts or becomes active
	$: if (isActive && businessData && plotlyChartContainer) {
		setTimeout(() => {
			initializePlotlyCharts();
		}, 100);
	}

	// Initialize Plotly charts
	async function initializePlotlyCharts() {
		if (!businessData) return;

		try {
			console.log("Initializing Plotly charts...");

			// Revenue Trend Chart (Line Chart)
			const revenueData = [
				{
					x: businessData.months,
					y: businessData.revenue,
					type: "scatter",
					mode: "lines+markers",
					name: "Revenue",
					line: { color: "#10b981", width: 3, shape: "spline" },
					marker: { color: "#10b981", size: 6 },
					fill: "tozeroy",
					fillcolor: "rgba(16, 185, 129, 0.1)",
				},
			];

			const revenueLayout = {
				title: {
					text: "REVENUE_TREND_ANALYSIS",
					font: {
						size: 11,
						color: "#0f172a",
						family: "ui-monospace, monospace",
						weight: "bold"
					},
				},
				xaxis: {
					showgrid: true,
					gridcolor: "#f1f5f9",
					zeroline: true,
					zerolinecolor: "#0f172a",
					zerolinewidth: 2,
					tickfont: {
						size: 10,
						family: "ui-monospace, monospace",
						color: "#64748b",
					},
				},
				yaxis: {
					showgrid: true,
					gridcolor: "#f1f5f9",
					tickprefix: "$",
					tickfont: {
						size: 10,
						family: "ui-monospace, monospace",
						color: "#64748b",
					},
				},
				paper_bgcolor: "transparent",
				plot_bgcolor: "transparent",
				margin: { t: 50, r: 20, b: 40, l: 60 },
				showlegend: false,
				height: 300,
			};

			// Sales by Category (Bar Chart)
			const categoryData = [
				{
					x: businessData.categories,
					y: businessData.sales,
					type: "bar",
					name: "Sales",
					marker: {
						color: "#3b82f6",
						line: { color: "rgba(255,255,255,0.8)", width: 1 },
					},
					text: businessData.sales.map(
						(val: number) => `$${val.toLocaleString()}`,
					),
					textposition: "auto",
					textfont: { family: "ui-monospace, monospace", size: 9 },
					hovertemplate: "<b>%{x}</b><br>$%{y:,.0f}<extra></extra>",
				},
			];

			const categoryLayout = {
				title: {
					text: "SALES_BY_CATEGORY",
					font: {
						size: 11,
						color: "#0f172a",
						family: "ui-monospace, monospace",
						weight: "bold"
					},
				},
				xaxis: {
					showgrid: false,
					zeroline: true,
					zerolinecolor: "#0f172a",
					zerolinewidth: 2,
					tickfont: {
						size: 10,
						family: "ui-monospace, monospace",
						color: "#64748b",
					},
				},
				yaxis: {
					showgrid: true,
					gridcolor: "#f1f5f9",
					tickprefix: "$",
					tickfont: {
						size: 10,
						family: "ui-monospace, monospace",
						color: "#64748b",
					},
				},
				paper_bgcolor: "transparent",
				plot_bgcolor: "transparent",
				margin: { t: 50, r: 20, b: 40, l: 60 },
				showlegend: false,
				height: 300,
			};

			// Regional Distribution (Pie Chart)
			const regionalData = [
				{
					values: businessData.percentages,
					labels: businessData.regions,
					type: "pie",
					hole: 0.4,
					textinfo: "label+percent",
					textposition: "outside",
					marker: {
						colors: [
							"#1e40af",
							"#1d4ed8",
							"#3b82f6",
							"#60a5fa",
							"#93c5fd",
						],
					},
					hoverlabel: { font: { family: "ui-monospace, monospace" } },
					hovertemplate:
						"<b>%{label}</b><br>%{percent}<br>%{value}% of total<extra></extra>",
					outsidetextfont: {
						size: 10,
						family: "ui-monospace, monospace",
						color: "#64748b",
					},
				},
			];

			const regionalLayout = {
				title: {
					text: "REGIONAL_DISTRIBUTION",
					font: {
						size: 12,
						color: "#64748b",
						family: "ui-monospace, monospace",
					},
				},
				paper_bgcolor: "transparent",
				plot_bgcolor: "transparent",
				margin: { t: 40, r: 20, b: 20, l: 20 },
				showlegend: true,
				legend: {
					font: {
						size: 10,
						family: "ui-monospace, monospace",
						color: "#64748b",
					},
					x: 0.5,
					y: -0.1,
					xanchor: "center",
					yanchor: "top",
					orientation: "h",
				},
				height: 300,
			};

			// Orders Trend (Area Chart)
			const ordersData = [
				{
					x: businessData.months,
					y: businessData.orders,
					type: "scatter",
					mode: "lines",
					name: "Orders",
					line: { color: "#3b82f6", width: 2 },
					fill: "tozeroy",
					fillcolor: "rgba(59, 130, 246, 0.1)",
					hovertemplate: "<b>%{x}</b><br>%{y} orders<extra></extra>",
				},
			];

			const ordersLayout = {
				title: {
					text: "MONTHLY_ORDER_VOLUME",
					font: {
						size: 12,
						color: "#64748b",
						family: "ui-monospace, monospace",
					},
				},
				xaxis: {
					showgrid: false,
					zeroline: false,
					tickfont: {
						size: 10,
						family: "ui-monospace, monospace",
						color: "#94a3b8",
					},
				},
				yaxis: {
					showgrid: true,
					gridcolor: "#f1f5f9",
					tickfont: {
						size: 10,
						family: "ui-monospace, monospace",
						color: "#94a3b8",
					},
				},
				paper_bgcolor: "transparent",
				plot_bgcolor: "transparent",
				margin: { t: 40, r: 20, b: 40, l: 60 },
				showlegend: false,
				height: 300,
			};

			// Render charts
			const containers = [
				"revenue-chart",
				"category-chart",
				"regional-chart",
				"orders-chart",
			];
			const chartData = [
				revenueData,
				categoryData,
				regionalData,
				ordersData,
			];
			const layouts = [
				revenueLayout,
				categoryLayout,
				regionalLayout,
				ordersLayout,
			];

			for (let i = 0; i < containers.length; i++) {
				const container = document.getElementById(containers[i]);
				if (container) {
					await Plotly.newPlot(container, chartData[i], layouts[i], {
						responsive: true,
					});
				}
			}

			plotlyChartsLoaded = true;
			console.log("Plotly charts initialized successfully");
		} catch (error) {
			console.error("Error initializing Plotly charts:", error);
		}
	}
</script>

<div class="plotly-demo space-y-8">
	<!-- KPI Section -->
	<section class="kpi-section">
		<div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
			<div class="kpi-card bg-white border-2 border-slate-900 p-5 flex flex-col justify-between relative overflow-hidden">
				<div class="absolute top-0 right-0 w-12 h-12 bg-slate-900/5 -mr-6 -mt-6 rotate-45"></div>
				<div class="flex justify-between items-start relative z-10">
					<div>
						<p class="text-[10px] font-mono font-bold text-slate-500 uppercase tracking-widest">
							Net_Revenue
						</p>
						<h3 class="text-3xl font-mono font-black text-slate-900 mt-2">
							${dashboardMetrics.totalRevenue.toLocaleString()}
						</h3>
					</div>
				</div>
				<div class="mt-6 flex items-center text-[10px] font-mono relative z-10">
					<span class="bg-emerald-100 text-emerald-700 px-1.5 py-0.5 font-bold uppercase tracking-tighter">
						+15.2%_INC
					</span>
					<span class="text-slate-400 ml-2">Vs_Prev_Period</span>
				</div>
			</div>

			<div class="kpi-card bg-white border-2 border-slate-900 p-5 flex flex-col justify-between relative overflow-hidden">
				<div class="absolute top-0 right-0 w-12 h-12 bg-slate-900/5 -mr-6 -mt-6 rotate-45"></div>
				<div class="flex justify-between items-start relative z-10">
					<div>
						<p class="text-[10px] font-mono font-bold text-slate-500 uppercase tracking-widest">
							Order_Count
						</p>
						<h3 class="text-3xl font-mono font-black text-slate-900 mt-2">
							{dashboardMetrics.totalOrders.toLocaleString()}
						</h3>
					</div>
				</div>
				<div class="mt-6 flex items-center text-[10px] font-mono relative z-10">
					<span class="bg-indigo-100 text-indigo-700 px-1.5 py-0.5 font-bold uppercase tracking-tighter">
						+12.8%_INC
					</span>
					<span class="text-slate-400 ml-2">Vs_Prev_Period</span>
				</div>
			</div>

			<div class="kpi-card bg-white border-2 border-slate-900 p-5 flex flex-col justify-between relative overflow-hidden">
				<div class="absolute top-0 right-0 w-12 h-12 bg-slate-900/5 -mr-6 -mt-6 rotate-45"></div>
				<div class="flex justify-between items-start relative z-10">
					<div>
						<p class="text-[10px] font-mono font-bold text-slate-500 uppercase tracking-widest">
							Avg_Unit_Val
						</p>
						<h3 class="text-3xl font-mono font-black text-slate-900 mt-2">
							${dashboardMetrics.avgOrderValue}
						</h3>
					</div>
				</div>
				<div class="mt-6 flex items-center text-[10px] font-mono relative z-10">
					<span class="bg-purple-100 text-purple-700 px-1.5 py-0.5 font-bold uppercase tracking-tighter">
						+2.1%_STB
					</span>
					<span class="text-slate-400 ml-2">Vs_Prev_Period</span>
				</div>
			</div>

			<div class="kpi-card bg-white border-2 border-slate-900 p-5 flex flex-col justify-between relative overflow-hidden">
				<div class="absolute top-0 right-0 w-12 h-12 bg-slate-900/5 -mr-6 -mt-6 rotate-45"></div>
				<div class="flex justify-between items-start relative z-10">
					<div>
						<p class="text-[10px] font-mono font-bold text-slate-500 uppercase tracking-widest">
							Conv_Rate
						</p>
						<h3 class="text-3xl font-mono font-black text-slate-900 mt-2">
							{dashboardMetrics.conversionRate}%
						</h3>
					</div>
				</div>
				<div class="mt-6 flex items-center text-[10px] font-mono relative z-10">
					<span class="bg-slate-100 text-slate-600 px-1.5 py-0.5 font-bold uppercase tracking-tighter">
						0.0%_STB
					</span>
					<span class="text-slate-400 ml-2">Vs_Prev_Period</span>
				</div>
			</div>
		</div>
	</section>

	<!-- Charts Grid -->
	<div class="grid grid-cols-1 xl:grid-cols-2 gap-6">
		<div class="chart-card bg-white border-2 border-slate-900 group">
			<div class="p-3 border-b-2 border-slate-900 bg-slate-50 flex justify-between items-center group-hover:bg-yellow-400 transition-colors">
				<h3 class="text-xs font-mono font-bold text-slate-900 uppercase tracking-widest">Revenue_Trend_Analysis</h3>
				<span class="text-[10px] font-mono text-slate-400">[0x_REVN]</span>
			</div>
			<div class="p-4 h-[350px]">
				<div
					bind:this={plotlyChartContainer}
					class="w-full h-full"
					id="revenue-chart"
				></div>
			</div>
		</div>

		<div class="chart-card bg-white border-2 border-slate-900 group">
			<div class="p-3 border-b-2 border-slate-900 bg-slate-50 flex justify-between items-center group-hover:bg-yellow-400 transition-colors">
				<h3 class="text-xs font-mono font-bold text-slate-900 uppercase tracking-widest">Sales_By_Category</h3>
				<span class="text-[10px] font-mono text-slate-400">[0x_SLSC]</span>
			</div>
			<div class="p-4 h-[350px]">
				<div class="w-full h-full" id="category-chart"></div>
			</div>
		</div>

		<div class="chart-card bg-white border-2 border-slate-900 group">
			<div class="p-3 border-b-2 border-slate-900 bg-slate-50 flex justify-between items-center group-hover:bg-yellow-400 transition-colors">
				<h3 class="text-xs font-mono font-bold text-slate-900 uppercase tracking-widest">Regional_Distribution</h3>
				<span class="text-[10px] font-mono text-slate-400">[0x_REGN]</span>
			</div>
			<div class="p-4 h-[350px]">
				<div class="w-full h-full" id="regional-chart"></div>
			</div>
		</div>

		<div class="chart-card bg-white border-2 border-slate-900 group">
			<div class="p-3 border-b-2 border-slate-900 bg-slate-50 flex justify-between items-center group-hover:bg-yellow-400 transition-colors">
				<h3 class="text-xs font-mono font-bold text-slate-900 uppercase tracking-widest">Monthly_Order_Volume</h3>
				<span class="text-[10px] font-mono text-slate-400">[0x_ORDR]</span>
			</div>
			<div class="p-4 h-[350px]">
				<div class="w-full h-full" id="orders-chart"></div>
			</div>
		</div>
	</div>
</div>

<style>
	/* Removed legacy shadow styles */
</style>
