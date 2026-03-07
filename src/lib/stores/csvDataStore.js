// @ts-nocheck
import { writable } from "svelte/store";

function createInitialState() {
  return {
    files: [],
    currentFileId: null,
    schema: new Map(),
    headers: new Map(),
    columns: new Map(),
    currentQuery: new Map(),
    currentPageResult: new Map(),
    parsedData: new Map(),
    filteredData: new Map(),
    fileStats: new Map(),
    selection: new Map(),
    isDirty: new Map(),
  };
}

function pageRowsToLegacyRows(page) {
  return (page?.rows || []).map((row) => ({
    __rowId: row.row_id,
    ...row.values,
  }));
}

function defaultQuery(fileId, pageSize = 25) {
  return {
    file_id: fileId,
    page: 1,
    page_size: pageSize,
    search: null,
    filters: [],
    sort: null,
  };
}

/** @type {import("svelte/store").Writable<any>} */
export const csvDataStore = writable(createInitialState());

export const csvDataActions = {
  loadTableResult(result) {
    csvDataStore.update((store) => {
      const fileSummary = {
        id: result.file_id,
        name: result.file_name,
        path: result.file_path,
        size: result.metadata?.file_size || 0,
        rowCount: result.metadata?.row_count || 0,
        columnCount: result.metadata?.column_count || 0,
        uploadedAt: new Date().toISOString(),
        dirty: false,
      };

      const existingIndex = store.files.findIndex((file) => file.id === result.file_id);
      if (existingIndex >= 0) {
        store.files[existingIndex] = { ...store.files[existingIndex], ...fileSummary };
      } else {
        store.files = [fileSummary, ...store.files];
      }

      store.currentFileId = result.file_id;
      store.schema.set(result.file_id, result.schema || []);
      store.headers.set(result.file_id, result.headers || []);
      store.columns.set(result.file_id, result.schema || []);
      store.fileStats.set(result.file_id, result.metadata || {});
      store.currentQuery.set(result.file_id, defaultQuery(result.file_id, result.preview_page?.page_size || 25));
      store.currentPageResult.set(result.file_id, result.preview_page || null);
      store.parsedData.set(result.file_id, pageRowsToLegacyRows(result.preview_page));
      store.filteredData.set(result.file_id, pageRowsToLegacyRows(result.preview_page));
      store.selection.set(result.file_id, new Set());
      store.isDirty.set(result.file_id, false);

      return { ...store };
    });
  },

  setCurrentFile(fileId) {
    csvDataStore.update((store) => {
      store.currentFileId = fileId;
      return { ...store };
    });
  },

  setTablePage(fileId, pageResult, query) {
    csvDataStore.update((store) => {
      store.currentFileId = fileId;
      if (query) {
        store.currentQuery.set(fileId, query);
      }
      store.currentPageResult.set(fileId, pageResult);
      const legacyRows = pageRowsToLegacyRows(pageResult);
      store.parsedData.set(fileId, legacyRows);
      store.filteredData.set(fileId, legacyRows);

      const fileIndex = store.files.findIndex((file) => file.id === fileId);
      if (fileIndex >= 0) {
        store.files[fileIndex] = {
          ...store.files[fileIndex],
          rowCount: pageResult?.total_rows ?? store.files[fileIndex].rowCount,
        };
      }

      const stats = store.fileStats.get(fileId);
      if (stats) {
        store.fileStats.set(fileId, {
          ...stats,
          row_count: pageResult?.total_rows ?? stats.row_count,
        });
      }

      return { ...store };
    });
  },

  setSchema(fileId, schema) {
    csvDataStore.update((store) => {
      store.schema.set(fileId, schema);
      store.columns.set(fileId, schema);
      store.headers.set(fileId, schema.map((column) => column.name));

      const fileIndex = store.files.findIndex((file) => file.id === fileId);
      if (fileIndex >= 0) {
        store.files[fileIndex] = {
          ...store.files[fileIndex],
          columnCount: schema.length,
        };
      }

      return { ...store };
    });
  },

  setFileStats(fileId, metadata) {
    csvDataStore.update((store) => {
      store.fileStats.set(fileId, metadata);

      const fileIndex = store.files.findIndex((file) => file.id === fileId);
      if (fileIndex >= 0) {
        store.files[fileIndex] = {
          ...store.files[fileIndex],
          size: metadata?.file_size ?? store.files[fileIndex].size,
          rowCount: metadata?.row_count ?? store.files[fileIndex].rowCount,
          columnCount: metadata?.column_count ?? store.files[fileIndex].columnCount,
        };
      }

      return { ...store };
    });
  },

  markDirty(fileId, dirty = true) {
    csvDataStore.update((store) => {
      store.isDirty.set(fileId, dirty);
      const fileIndex = store.files.findIndex((file) => file.id === fileId);
      if (fileIndex >= 0) {
        store.files[fileIndex] = { ...store.files[fileIndex], dirty };
      }
      return { ...store };
    });
  },

  setSelection(fileId, rowIds) {
    csvDataStore.update((store) => {
      store.selection.set(fileId, new Set(rowIds));
      return { ...store };
    });
  },

  toggleSelectedRow(fileId, rowId) {
    csvDataStore.update((store) => {
      const selectedRows = new Set(store.selection.get(fileId) || []);
      if (selectedRows.has(rowId)) {
        selectedRows.delete(rowId);
      } else {
        selectedRows.add(rowId);
      }
      store.selection.set(fileId, selectedRows);
      return { ...store };
    });
  },

  clearSelection(fileId) {
    csvDataStore.update((store) => {
      store.selection.set(fileId, new Set());
      return { ...store };
    });
  },

  updateFile(fileId, updates) {
    csvDataStore.update((store) => {
      const fileIndex = store.files.findIndex((file) => file.id === fileId);
      if (fileIndex >= 0) {
        store.files[fileIndex] = { ...store.files[fileIndex], ...updates };
      }
      return { ...store };
    });
  },

  // Legacy helpers retained for existing visualization components.
  setParsedData(fileId, data, columns) {
    csvDataStore.update((store) => {
      store.parsedData.set(fileId, data);
      store.filteredData.set(fileId, data);
      store.columns.set(fileId, columns);
      store.schema.set(fileId, columns);
      return { ...store };
    });
  },

  setFilteredData(fileId, filteredData) {
    csvDataStore.update((store) => {
      store.filteredData.set(fileId, filteredData);
      return { ...store };
    });
  },

  addFile(fileData) {
    let fileId = null;
    csvDataStore.update((store) => {
      fileId = `${Date.now()}_${Math.random().toString(36).slice(2, 11)}`;
      store.files = [
        {
          id: fileId,
          name: fileData.name,
          path: fileData.path,
          size: fileData.size || 0,
          rowCount: fileData.rowCount || 0,
          columnCount: fileData.columnCount || 0,
          uploadedAt: new Date().toISOString(),
          dirty: false,
        },
        ...store.files,
      ];
      return { ...store };
    });
    return fileId;
  },

  removeFile(fileId) {
    csvDataStore.update((store) => {
      store.files = store.files.filter((file) => file.id !== fileId);
      store.schema.delete(fileId);
      store.headers.delete(fileId);
      store.columns.delete(fileId);
      store.currentQuery.delete(fileId);
      store.currentPageResult.delete(fileId);
      store.parsedData.delete(fileId);
      store.filteredData.delete(fileId);
      store.fileStats.delete(fileId);
      store.selection.delete(fileId);
      store.isDirty.delete(fileId);

      if (store.currentFileId === fileId) {
        store.currentFileId = store.files[0]?.id || null;
      }

      return { ...store };
    });
  },

  clearAll() {
    csvDataStore.set(createInitialState());
  },
};
