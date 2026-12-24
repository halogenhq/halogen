import type { FileDetails } from '@halogenhq/core';

export type FileItemValue = {
    value: string;
    label: string;
    preview?: string;
    downloadUrl?: string;
    file?: FileDetails;
};

// A file that uploads, or failed to.
export type Pending = {
    key: number;
    name: string;
    progress: number;
    error?: string;
    controller: AbortController;
};

// Waits for the user to crop it in the image editor before it uploads.
export type Editing = { key: number; file: File };
