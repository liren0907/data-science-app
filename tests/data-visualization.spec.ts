import { test, expect } from '@playwright/test';

test.describe('Data Science App Frontend', () => {
    test('should load the home page and have correct title', async ({ page }) => {
        await page.goto('/');

        // Check for a known element, e.g., the main heading if it exists
        // The page header in data-visualization (+page.svelte) says "Data Visualization"
        // Let's check the title first which we saw in +layout.svelte or similar
        // The head in +page.svelte (data-visualization) sets title to "Data Visualization - AI Surveillance System"

        await page.goto('/data-visualization');
        // The current title in app.html is "Inferencer Viewer"
        await expect(page).toHaveTitle(/Inferencer Viewer/);

        // Check for the heading which is definitely in +page.svelte
        const heading = page.getByRole('heading', { name: 'Data Visualization' });
        await expect(heading).toBeVisible();
    });

    test('should switch between Plotly and D3 tabs', async ({ page }) => {
        await page.goto('/data-visualization');

        // Check Plotly tab is active by default
        const plotlyBtn = page.getByRole('button', { name: 'Business Analytics' });
        const d3Btn = page.getByRole('button', { name: 'Scientific Data' });

        // The active class in +page.svelte is "bg-white text-blue-600 shadow-sm"
        await expect(plotlyBtn).toHaveClass(/bg-white text-blue-600/);

        // Click D3 tab
        await d3Btn.click();

        // Check D3 tab is now active
        await expect(d3Btn).toHaveClass(/bg-white text-blue-600/);
        await expect(plotlyBtn).not.toHaveClass(/bg-white text-blue-600/);
    });
});
