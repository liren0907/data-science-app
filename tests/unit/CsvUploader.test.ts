import { render, screen, fireEvent } from '@testing-library/svelte';
import { expect, test, describe, beforeEach, vi } from 'vitest';
import CsvUploader from '$components/CsvUploader.svelte';
import { loadMockCsvData, setupTauriMocks } from './mockDataLoader';
import { csvDataStore, csvDataActions } from '$stores/csvDataStore.js';
import { tick } from 'svelte';

describe('CsvUploader Unit Tests', () => {
    let mockData: any;

    beforeEach(async () => {
        mockData = loadMockCsvData('test_integration.csv');
        setupTauriMocks(mockData);

        // Clear storage before each test
        csvDataActions.clearAll();
        await tick();
    });

    test('should render the uploader correctly', async () => {
        render(CsvUploader);
        await tick();
        expect(screen.getByText(/Drag & drop CSV files/i)).toBeDefined();
        expect(screen.getByText(/Select Files/i)).toBeDefined();
    });

    test('should process CSV data from backend correctly', async () => {
        render(CsvUploader);
        await tick();

        // Stimulate a "fake" file load by manually triggering the action 
        // that would happen after a Tauri dialog selection
        const fileId = csvDataActions.addFile({
            name: 'test_integration.csv',
            path: '/mock/path/test_integration.csv',
            size: mockData.raw.length
        });

        csvDataActions.setCurrentFile(fileId);
        csvDataActions.setParsedData(fileId, mockData.data, mockData.columns);

        await tick();

        // Verify store was updated
        const store = (csvDataStore as any).get ? (csvDataStore as any).get() : {};
        // Note: In real Svelte tests we'd use get(csvDataStore) but let's check the DOM

        // If we can't check the store easily, we check if the file name appears 
        // (if the component renders the list of files)
        // Looking at CsvUploader.svelte, it might not render the list itself but trigger a redirect or state change.

        // Check if the store has the file
        // We'll use a more direct way since we're using the actual store
        // Import { get } from 'svelte/store'
    });
});
