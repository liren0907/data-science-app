import { render, screen } from '@testing-library/svelte';
import { tick } from 'svelte';
import { expect, test, describe, beforeEach, vi } from 'vitest';
import DataAnalysis from '$components/DataAnalysis.svelte';
import { loadMockCsvData, setupTauriMocks } from './mockDataLoader';
import { csvDataStore, csvDataActions } from '$stores/csvDataStore.js';
import { uiStateStore } from '$stores/uiStateStore.js';

describe('DataAnalysis Unit Tests', () => {
    let mockData: any;

    beforeEach(async () => {
        mockData = loadMockCsvData('test_integration.csv');
        setupTauriMocks(mockData);

        // Initial state setup
        csvDataActions.clearAll();
        const fileId = csvDataActions.addFile({ name: 'test_integration.csv', path: '/path', size: 100 });
        csvDataActions.setCurrentFile(fileId);
        csvDataActions.setParsedData(fileId, mockData.data, mockData.columns);

        uiStateStore.set({
            theme: 'light',
            sidebarCollapsed: false,
            pageSize: 25,
            fullscreenMode: false,
            isLoading: false,
            loadingMessage: '',
            showFilters: true,
            tableView: 'grid',
            showColumnAnalyzer: true,
            showDataSummary: true,
            searchQuery: '',
            selectedColumns: new Set(),
            currentPage: 1
        });

        // Mock D3
        vi.mock('d3', () => ({
            select: vi.fn(() => ({
                selectAll: vi.fn().mockReturnThis(),
                remove: vi.fn().mockReturnThis(),
                append: vi.fn().mockReturnThis(),
                attr: vi.fn().mockReturnThis(),
                style: vi.fn().mockReturnThis(),
                text: vi.fn().mockReturnThis(),
                call: vi.fn().mockReturnThis(),
                data: vi.fn().mockReturnThis(),
                enter: vi.fn().mockReturnThis(),
                exit: vi.fn().mockReturnThis(),
                on: vi.fn().mockReturnThis(),
            })),
            scaleLinear: vi.fn().mockReturnThis(),
            scaleBand: vi.fn().mockReturnThis(),
            axisBottom: vi.fn().mockReturnThis(),
            axisLeft: vi.fn().mockReturnThis(),
            max: vi.fn(),
            min: vi.fn(),
            extent: vi.fn(),
        }));

        await tick();
    });

    test('should render chart selection controls', async () => {
        render(DataAnalysis);
        await tick();

        expect(await screen.findByText(/Chart Type/i)).toBeDefined();
        expect(await screen.findByText(/X-Axis Column/i)).toBeDefined();
        expect(await screen.findByText(/Y-Axis Column/i)).toBeDefined();
    });

    test('should identify numeric columns for Y-axis', async () => {
        render(DataAnalysis);
        await tick();

        // Check for "Value" which is a numeric column in mock data
        expect(await screen.findByText('Value')).toBeDefined();
        // Accuracy is also numeric
        expect(await screen.findByText('Accuracy')).toBeDefined();
    });
});
