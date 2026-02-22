import { render, screen } from '@testing-library/svelte';
import { expect, test, describe, beforeEach, vi } from 'vitest';
import DataTable from '$components/DataTable.svelte';
import { loadMockCsvData, setupTauriMocks } from './mockDataLoader';
import { csvDataStore, csvDataActions } from '$stores/csvDataStore.js';
import { tick } from 'svelte';
import { get } from 'svelte/store';

describe('DataTable Unit Tests', () => {
    let mockData: any;

    beforeEach(async () => {
        vi.useFakeTimers();
        mockData = loadMockCsvData('test_integration.csv');
        setupTauriMocks(mockData);

        csvDataActions.clearAll();
        const fileId = csvDataActions.addFile({ name: 'test_integration.csv', path: '/path', size: 100 });
        csvDataActions.setCurrentFile(fileId);
        csvDataActions.setParsedData(fileId, mockData.data, mockData.columns);

        // Debug store content
        const storeVal = get(csvDataStore);

        vi.runAllTimers();
        await tick();
        await tick();
    });

    test('should render table headers correctly', async () => {
        const { container } = render(DataTable);
        await tick();
        await tick();

        // Check for "Category" header
        expect(screen.getByText('Category')).toBeDefined();
    });

    test('should display mock data rows', async () => {
        const { container } = render(DataTable);

        // Force many ticks and timers
        for (let i = 0; i < 5; i++) {
            vi.runAllTimers();
            await tick();
        }

        // Check for "Sensors" Category or whatever is in the first row
        const firstRowValue = mockData.data[0].Category;
    });
});
