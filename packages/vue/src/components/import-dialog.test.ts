// @vitest-environment jsdom
import type { Component } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { fireEvent, screen, waitFor } from '@testing-library/vue';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { h } from 'vue';
import { cleanup, render } from '@/test/draw';
import ImportDialog from '@/components/import-dialog.vue';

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
    it("writes the row limit in the locale's digits and lines the mapping's selects up (UX-074)", async () => {
        await render(() =>
            h(ImportDialog, {
                action: { name: 'import', label: 'Import', requiresConfirmation: false },
                importer,
                url: '/admin/posts/imports',
                resourceUrl: '/admin/posts',
                slug: 'posts',
                label: 'posts',
                open: true,
                'onUpdate:open': () => {},
            }),
        );
        expect(screen.getByText(/up to 10,000 rows/)).toBeTruthy();
        const file = new File(['title,published_at\nHello,2026-12-01\n'], 'posts.csv', { type: 'text/csv' });
        await fireEvent.change(document.querySelector('input[type=file]')!, { target: { files: [file] } });
        const selects = await waitFor(() => {
            const found = screen.getAllByRole('combobox');
            expect(found).toHaveLength(2);
            return found;
        });
        for (const select of selects) {
            const label = select.closest('[data-slot="field"]')!.querySelector('label')!;
            expect(label.className).toMatch(/(^|\s)min-w-0 flex-1!(\s|$)/);
            expect(select.parentElement!.className).toMatch(/(^|\s)min-w-0 flex-1(\s|$)/);
        }
    });

    it('lists the columns that the file holds until a file is chosen, under a drop zone named by its label', async () => {
        await render(() =>
            h(ImportDialog, {
                action: { name: 'import', label: 'Import', requiresConfirmation: false },
                importer,
                url: '/admin/posts/imports',
                resourceUrl: '/admin/posts',
                slug: 'posts',
                label: 'posts',
                open: true,
                'onUpdate:open': () => {},
            }),
        );
        expect(screen.getByRole('button', { name: 'File: browse' })).toBeTruthy();
        expect(screen.getByText('CSV or Excel (.xlsx), up to 10,000 rows')).toBeTruthy();
        expect(screen.getByText('Columns that the file holds')).toBeTruthy();
        expect(screen.getByText('Title').nextElementSibling!.textContent).toBe(
            'Required · for example Rust in production',
        );
        expect(screen.getByText('Date of first publication on the website').nextElementSibling!.textContent).toBe(
            'Optional',
        );

        const file = new File(['title\nHello\n'], 'posts.csv', { type: 'text/csv' });
        await fireEvent.change(document.querySelector('input[type=file]')!, { target: { files: [file] } });
        await waitFor(() => expect(screen.queryByText('Columns that the file holds')).toBeNull());
        expect(screen.getByText('posts.csv')).toBeTruthy();
    });

    it('sends its options as JSON beside the file, and waits for their fields', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const options = [{ component: 'Toggle', name: 'send_confirmation', label: 'Send the email', required: false }];
        await render(() =>
            h(ImportDialog, {
                action: { name: 'import', label: 'Import', requiresConfirmation: false },
                importer: { ...importer, options: options as Component[] },
                url: '/admin/posts/imports',
                resourceUrl: '/admin/posts',
                slug: 'posts',
                label: 'posts',
                open: true,
                'onUpdate:open': () => {},
            }),
        );
        await fireEvent.click(await screen.findByRole('switch', { name: 'Send the email' }));
        const file = new File(['title\nHello\n'], 'posts.csv', { type: 'text/csv' });
        await fireEvent.change(document.querySelector('input[type=file]')!, { target: { files: [file] } });
        await waitFor(() => expect(screen.getByText('posts.csv')).toBeTruthy());
        await fireEvent.click(screen.getByRole('button', { name: 'Import' }));
        expect(post).toHaveBeenCalledWith(
            '/admin/posts/imports',
            expect.objectContaining({ file, options: '{"send_confirmation":true}' }),
            expect.anything(),
        );
    });

    it("keeps its buttons in the dialog's footer", async () => {
        await render(() =>
            h(ImportDialog, {
                action: { name: 'import', label: 'Import', requiresConfirmation: false },
                importer,
                url: '/admin/posts/imports',
                resourceUrl: '/admin/posts',
                slug: 'posts',
                label: 'posts',
                open: true,
                'onUpdate:open': () => {},
            }),
        );
        const footer = document.querySelector('[data-slot="dialog-footer"]')!;
        expect(footer.contains(screen.getByRole('button', { name: 'Cancel' }))).toBe(true);
        expect(footer.contains(screen.getByRole('button', { name: 'File: browse' }))).toBe(false);
    });
});
