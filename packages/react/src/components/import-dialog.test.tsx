// @vitest-environment jsdom
import type { Component } from '@halogenhq/core';
import { router } from '@inertiajs/react';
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
    it("writes the row limit in the locale's digits and lines the mapping's selects up (UX-074)", async () => {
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
        expect(screen.getByText(/at most 10,000 rows/)).toBeTruthy();
        const file = new File(['title,published_at\nHello,2026-12-01\n'], 'posts.csv', { type: 'text/csv' });
        fireEvent.change(document.querySelector('input[type=file]')!, { target: { files: [file] } });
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
        expect(screen.getByRole('button', { name: 'File' })).toBeTruthy();
        expect(screen.getByText('A CSV file or an Excel workbook (.xlsx).')).toBeTruthy();
        expect(screen.getByText('Columns that the file holds')).toBeTruthy();
        expect(screen.getByText('Title').nextElementSibling!.textContent).toBe(
            'Required · for example Rust in production',
        );
        expect(screen.getByText('Date of first publication on the website').nextElementSibling!.textContent).toBe(
            'Optional',
        );

        const file = new File(['title\nHello\n'], 'posts.csv', { type: 'text/csv' });
        fireEvent.change(document.querySelector('input[type=file]')!, { target: { files: [file] } });
        await waitFor(() => expect(screen.queryByText('Columns that the file holds')).toBeNull());
        expect(screen.getByText('posts.csv')).toBeTruthy();
    });

    it('sends its options as JSON beside the file, and waits for their fields', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const options = [{ component: 'Toggle', name: 'send_confirmation', label: 'Send the email', required: false }];
        render(
            <ImportDialog
                action={{ name: 'import', label: 'Import', requiresConfirmation: false }}
                importer={{ ...importer, options: options as Component[] }}
                url="/admin/posts/imports"
                resourceUrl="/admin/posts"
                slug="posts"
                label="posts"
                open
                onOpenChange={() => {}}
            />,
        );
        fireEvent.click(await screen.findByRole('switch', { name: 'Send the email' }));
        const file = new File(['title\nHello\n'], 'posts.csv', { type: 'text/csv' });
        fireEvent.change(document.querySelector('input[type=file]')!, { target: { files: [file] } });
        await waitFor(() => expect(screen.getByText('posts.csv')).toBeTruthy());
        fireEvent.click(screen.getByRole('button', { name: 'Import' }));
        expect(post).toHaveBeenCalledWith(
            '/admin/posts/imports',
            expect.objectContaining({ file, options: '{"send_confirmation":true}' }),
            expect.anything(),
        );
    });

    it('scrolls its body between the heading and the buttons', () => {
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
        const body = document.querySelector('.modal-body')!;
        expect(body.contains(screen.getByRole('button', { name: 'File' }))).toBe(true);
        expect(body.contains(screen.getByRole('heading'))).toBe(false);
        expect(body.contains(screen.getByRole('button', { name: 'Cancel' }))).toBe(false);
    });
});
