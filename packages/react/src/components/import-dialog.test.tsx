// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { ImportDialog } from '@/components/import-dialog';

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

const importer = {
    maxRows: 10000,
    columns: [
        { name: 'title', label: 'Title', requiredMapping: true, example: 'Rust in production' },
        { name: 'published_at', label: 'Date of first publication on the website' },
    ],
};

describe('ImportDialog', () => {
    it("writes the row limit in the locale's digits and asks for each column (UX-074)", async () => {
        render(
            <ImportDialog
                action={{ name: 'import', label: 'Import', requiresConfirmation: false }}
                importer={importer}
                url="/admin/posts/imports"
                resourceUrl="/admin/posts"
                slug="posts"
                label="posts"
                open
                onOpenChange={() => {}}
            />,
        );
        expect(screen.getByText(/up to 10,000 rows/)).toBeTruthy();
        const file = new File(['title,published_at\nHello,2026-12-01\n'], 'posts.csv', { type: 'text/csv' });
        fireEvent.change(document.querySelector('input[type=file]')!, { target: { files: [file] } });
        await waitFor(() => expect(screen.getAllByRole('combobox')).toHaveLength(2));
    });

    it("keeps its buttons in the dialog's footer", () => {
        render(
            <ImportDialog
                action={{ name: 'import', label: 'Import', requiresConfirmation: false }}
                importer={importer}
                url="/admin/posts/imports"
                resourceUrl="/admin/posts"
                slug="posts"
                label="posts"
                open
                onOpenChange={() => {}}
            />,
        );
        const footer = document.querySelector('[data-slot="dialog-footer"]')!;
        expect(footer.contains(screen.getByRole('button', { name: 'Cancel' }))).toBe(true);
        expect(footer.contains(screen.getByRole('button', { name: 'File: browse' }))).toBe(false);
    });
});
