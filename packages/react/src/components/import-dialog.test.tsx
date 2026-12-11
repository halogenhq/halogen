// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { ImportDialog } from '@/components/import-dialog';

afterEach(cleanup);

const importer = {
    maxRows: 10000,
    columns: [
        { name: 'title', label: 'Title', isMappingRequired: true },
        { name: 'published_at', label: 'Date of first publication on the website' },
    ],
};

describe('ImportDialog', () => {
    it("writes the row limit in the locale's digits and lines the mapping's selects up (UX-074)", async () => {
        render(
            <ImportDialog
                importer={importer}
                url="/admin/posts/imports"
                slug="posts"
                label="posts"
                open
                onOpenChange={() => {}}
            />,
        );
        expect(screen.getByText(/at most 10,000 rows/)).toBeTruthy();
        const file = new File(['title,published_at\nHello,2026-12-01\n'], 'posts.csv', { type: 'text/csv' });
        fireEvent.change(screen.getByLabelText('File'), { target: { files: [file] } });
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
});
