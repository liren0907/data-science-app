<script lang="ts">
    import { goto } from "$app/navigation";
    import { invoke } from "@tauri-apps/api/core";
    import { open } from "@tauri-apps/plugin-dialog";

    import { csvDataActions } from "$lib/stores/csvDataStore.js";
    import { fileStore, fileActions } from "$lib/stores/fileStore.js";
    import { uiStateActions } from "$lib/stores/uiStateStore.js";

    // Remove frontend parsing utilities - using Rust backend instead
    // import { parseCsvWithTypes, validateCsvFormat } from '../utils/csvParser.js';
    // import { calculateDatasetStats } from '../utils/dataAnalyzer.js';

    // Drag and drop state
    let isDragOver = false;
    let dragCounter = 0;

    // File processing
    let processingFiles = new Set<string>();
    let currentProcessingFile: string | null = null;

    // Event handlers
    function handleDragEnter(event: DragEvent) {
        event.preventDefault();
        dragCounter++;
        isDragOver = true;
    }

    function handleDragLeave(event: DragEvent) {
        event.preventDefault();
        dragCounter--;
        if (dragCounter === 0) {
            isDragOver = false;
        }
    }

    function handleDragOver(event: DragEvent) {
        event.preventDefault();
        if (event.dataTransfer) {
            event.dataTransfer.dropEffect = "copy";
        }
    }

    async function handleDrop(event: DragEvent) {
        event.preventDefault();
        isDragOver = false;
        dragCounter = 0;

        console.log("Drop event dataTransfer:", event.dataTransfer);
        console.log("Drop event files:", event.dataTransfer?.files);
        console.log("Drop event items:", event.dataTransfer?.items);

        if (!event.dataTransfer) {
            showError("No data transfer available");
            return;
        }

        // Check if we have files from dataTransfer
        if (event.dataTransfer.files && event.dataTransfer.files.length > 0) {
            console.log("Processing files from dataTransfer.files");
            const files = Array.from(event.dataTransfer.files);
            await processFiles(files);
            return;
        }

        // Check if we have items (might contain file paths)
        if (event.dataTransfer.items && event.dataTransfer.items.length > 0) {
            console.log("Processing files from dataTransfer.items");
            for (let i = 0; i < event.dataTransfer.items.length; i++) {
                const item = event.dataTransfer.items[i];
                console.log("Item:", item);
                if (item.kind === "file") {
                    const file = item.getAsFile();
                    console.log("File from item:", file);
                    if (file) {
                        await processFiles([file]);
                        return;
                    }
                }
            }
        }

        // If we get here, drag and drop didn't work as expected
        showError(
            'Drag and drop is not supported in this environment. Please use the "Select Files" button instead.',
        );
    }

    // File selection via dialog
    async function selectFiles() {
        try {
            const selected = await open({
                multiple: true,
                filters: [
                    {
                        name: "CSV Files",
                        extensions: ["csv", "tsv", "txt"],
                    },
                ],
            });

            if (selected && Array.isArray(selected)) {
                // Convert file paths to File objects for processing
                const files = selected.map((path) => ({
                    path: path,
                    name: path.split("/").pop() || "unknown.csv",
                    size: 0, // We'll get this from Tauri
                    type: "text/csv",
                })) as any[];
                await processFiles(files as any);
            }
        } catch (error: any) {
            console.error("Error selecting files:", error);
            showError(
                "Error selecting files: " + (error?.message || "Unknown error"),
            );
        }
    }

    // Process uploaded files
    async function processFiles(files: any[]) {
        if (!Array.isArray(files)) {
            console.error("processFiles: files is not an array:", files);
            showError("Invalid file selection");
            return;
        }

        for (const file of files) {
            const safeFileName =
                file?.name ||
                file?.path?.split("/").pop() ||
                "unknown_file.csv";

            if (processingFiles.has(safeFileName)) {
                showError(`File "${safeFileName}" is already being processed`);
                continue;
            }

            processingFiles.add(safeFileName);
            currentProcessingFile = safeFileName;

            try {
                await processSingleFile(file);
            } catch (error: any) {
                let errorMessage = "Unknown error";
                try {
                    if (error && typeof error === "object") {
                        errorMessage =
                            error.message ||
                            error.toString() ||
                            "Unknown error";
                    } else if (typeof error === "string") {
                        errorMessage = error;
                    }
                } catch (msgError) {
                    console.error(
                        "Error extracting message from error object:",
                        msgError,
                    );
                    errorMessage = "Error processing file";
                }

                showError(
                    "Error processing " + safeFileName + ": " + errorMessage,
                );
            } finally {
                processingFiles.delete(safeFileName);
                currentProcessingFile = null;
            }
        }
    }

    // Process a single file
    async function processSingleFile(file: any) {
        if (!file || typeof file !== "object") {
            throw new Error("Invalid file object provided");
        }

        const fileName =
            file?.name || file?.path?.split("/").pop() || "unknown_file.csv";
        const filePath = file?.path || file?.name;

        if (!filePath) {
            throw new Error("File path is required but not provided");
        }

        const pendingFileId = csvDataActions.addFile({
            name: fileName,
            path: filePath,
            size: file?.size || 0,
        });

        try {
            uiStateActions.setLoading(true, `Processing ${fileName}...`);
            fileActions.addUploadedFile(pendingFileId, file);
            fileActions.updateProcessingStatus(
                pendingFileId,
                "processing",
                20,
                "Importing through Rust backend...",
            );

            const result = await invoke("import_csv_to_store", {
                filePath,
            });

            csvDataActions.removeFile(pendingFileId);
            csvDataActions.loadTableResult(result);
            fileActions.removeFile(pendingFileId);

            await goto(`/table?fileId=${result.file_id}`);
        } catch (error: any) {
            const errorMessage =
                error?.message || String(error) || "Unknown error";

            try {
                fileActions.updateProcessingStatus(
                    pendingFileId,
                    "failed",
                    0,
                    errorMessage,
                );
                csvDataActions.removeFile(pendingFileId);
            } catch (storeError) {
                console.error("Error updating file status:", storeError);
            }

            const newError = new Error(
                "Failed to process file " + fileName + ": " + errorMessage,
            );
            newError.cause = error;
            throw newError;
        } finally {
            uiStateActions.setLoading(false);
        }
    }

    // Show error message
    function showError(message: string) {
        // For now, just log to console. In a full implementation,
        // you'd want to show a toast notification or modal
        try {
            console.error("CSV Uploader Error:", message);
            alert(message); // Temporary solution
        } catch (displayError) {
            // If there's an issue displaying the error, log it safely
            console.error("Error displaying error message:", displayError);
            console.error("Original error message:", String(message));
            alert(
                "An error occurred while processing the file. Please check the console for details.",
            );
        }
    }

    // Format file size
    function formatFileSize(bytes: number): string {
        if (bytes === 0) return "0 Bytes";
        const k = 1024;
        const sizes = ["Bytes", "KB", "MB", "GB"];
        const i = Math.floor(Math.log(bytes) / Math.log(k));
        return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + " " + sizes[i];
    }

    // Reactive statements for UI
    $: isProcessing = processingFiles.size > 0;
    $: processingCount = processingFiles.size;
    $: currentFile = currentProcessingFile;
</script>

<div class="csv-uploader-compact">
    <div class="upload-bar">
        <!-- Compact Drag and Drop Zone -->
        <div
            class="drop-zone-compact"
            class:drag-over={isDragOver}
            class:processing={isProcessing}
            on:dragenter={handleDragEnter}
            on:dragleave={handleDragLeave}
            on:dragover={handleDragOver}
            on:drop={handleDrop}
            role="button"
            tabindex="0"
            aria-label="Drop zone for CSV files"
        >
            {#if isProcessing}
                <div class="processing-compact">
                    <div class="spinner-small"></div>
                    <span class="processing-text-compact">
                        Processing {currentFile || "files"}...
                    </span>
                </div>
            {:else}
                <div class="drop-zone-content-compact">
                    <span class="drop-icon">{isDragOver ? "📥" : "📄"}</span>
                    <span class="drop-text">
                        {isDragOver
                            ? "Drop CSV files here"
                            : "Drag & drop CSV files"}
                    </span>
                </div>
            {/if}
        </div>

        <!-- Compact Select Button -->
        <button
            class="select-files-compact"
            on:click={selectFiles}
            disabled={isProcessing}
            title="Select CSV files"
        >
            {isProcessing ? "⏳ Processing..." : "📁 Select Files"}
        </button>
    </div>
</div>

<style>
    .upload-bar {
        display: flex;
        align-items: center;
        gap: 1rem;
        background: #ffffff;
        padding: 0.5rem 1rem;
        border: 2px solid #0f172a;
    }

    /* Compact Drop Zone */
    .drop-zone-compact {
        flex: 1;
        border: 2px dashed #0f172a;
        padding: 0.5rem 1rem;
        text-align: center;
        transition: all 0.1s ease;
        cursor: pointer;
        background: #ffffff;
        min-height: 40px;
        display: flex;
        align-items: center;
        justify-content: center;
        position: relative;
    }

    .drop-zone-compact:hover:not(.processing) {
        background: #f8fafc;
    }

    .drop-zone-compact.drag-over {
        background: #fef08a; /* Yellow-200 */
    }

    .drop-zone-compact.processing {
        background: #eff6ff; /* Blue-50 */
    }

    /* Drop Zone Content */
    .drop-zone-content-compact {
        display: flex;
        align-items: center;
        gap: 0.5rem;
    }

    .drop-icon {
        font-size: 1rem;
        filter: grayscale(1);
    }

    .drop-text {
        font-size: 0.75rem;
        font-weight: 900;
        color: #0f172a;
        text-transform: uppercase;
        letter-spacing: 0.05em;
        font-family: ui-monospace, monospace;
    }

    /* Processing State */
    .processing-compact {
        display: flex;
        align-items: center;
        gap: 0.5rem;
    }

    .spinner-small {
        width: 14px;
        height: 14px;
        border: 2px solid #e2e8f0;
        border-top: 2px solid #0f172a;
        border-radius: 0; /* Square spinner for industrial feel */
        animation: spin 0.8s linear infinite;
    }

    @keyframes spin {
        0% {
            transform: rotate(0deg);
        }
        100% {
            transform: rotate(360deg);
        }
    }

    .processing-text-compact {
        font-size: 0.7rem;
        font-weight: 800;
        color: #0f172a;
        font-family: ui-monospace, monospace;
        text-transform: uppercase;
    }

    /* Select Files Button */
    .select-files-compact {
        background: #eab308; /* Primary Yellow */
        color: #0f172a;
        border: 2px solid #0f172a;
        padding: 0.4rem 1rem;
        font-weight: 900;
        font-size: 0.75rem;
        text-transform: uppercase;
        letter-spacing: 0.05em;
        cursor: pointer;
        transition: all 0.05s ease;
        white-space: nowrap;
        font-family: ui-monospace, monospace;
        font-style: italic;
    }

    .select-files-compact:hover:not(:disabled) {
        background: #ca8a04;
    }

    .select-files-compact:active:not(:disabled) {
        transform: translate(1px, 1px);
    }

    .select-files-compact:disabled {
        opacity: 0.5;
        background: #e2e8f0;
        cursor: not-allowed;
    }

    /* Responsive Design */
    @media (max-width: 480px) {
        .upload-bar {
            flex-direction: column;
            gap: 0.5rem;
            padding: 0.5rem;
        }
        .drop-zone-compact, .select-files-compact {
            width: 100%;
        }
    }
</style>
