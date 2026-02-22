import '@testing-library/jest-dom';
import { vi } from 'vitest';

// Mock Tauri API
vi.mock('@tauri-apps/api/core', () => ({
    invoke: vi.fn(),
}));

vi.mock('@tauri-apps/plugin-dialog', () => ({
    open: vi.fn(),
}));

// Mock SvelteKit stores
vi.mock('$app/stores', () => ({
    page: {
        subscribe: vi.fn((fn) => {
            fn({ url: { pathname: '/' } });
            return () => { };
        }),
    },
}));
