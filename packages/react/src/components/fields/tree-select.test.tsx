// @vitest-environment jsdom
import { isPresented, type PresentedField, type TreeSelect } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { FieldValue } from '@/components/entries/field-value';
import { nest, TreeSelectField } from '@/components/fields/tree-select';
import { base } from '@/test/fields';
import { serveOptions } from '@/test/combobox';

afterEach(() => {
    cleanup();
    if (vi.isFakeTimers()) vi.runOnlyPendingTimers();
    vi.restoreAllMocks();
    vi.useRealTimers();
});

const url = '/admin/posts';

describe('TreeSelectField', () => {
    const categories = [
        { value: '1', label: 'Engineering' },
        { value: '2', label: 'Rust', parent: '1' },
        { value: '3', label: 'Async', parent: '2' },
        { value: '4', label: 'Culture' },
    ];

    it('nests the options under their parents, leaving out those whose parent is missing', () => {
        expect(nest(categories.filter((category) => category.value !== '2'))).toEqual([
            { value: '1', label: 'Engineering' },
            { value: '4', label: 'Culture' },
        ]);
        expect(nest(categories)[0]).toEqual({
            value: '1',
            label: 'Engineering',
            children: [{ value: '2', label: 'Rust', children: [{ value: '3', label: 'Async' }] }],
        });
    });

    it('opens the tree, with the chosen record shown, and writes the record chosen in it', async () => {
        const request = serveOptions(categories);
        const component: TreeSelect = {
            ...base,
            name: 'parent_id',
            label: 'Parent',
            nullable: true,
            relationship: { titleAttribute: 'name', preload: true, ignoreRecord: true },
        };
        const onChange = vi.fn<(value: FormDataConvertible) => void>();
        render(
            <TreeSelectField
                component={component}
                optionsUrl={url}
                optionLabel="Rust"
                recordKey="9"
                value="2"
                id="parent_id"
                disabled={false}
                onChange={onChange}
            />,
        );
        await waitFor(() =>
            expect(request).toHaveBeenCalledWith(
                expect.objectContaining({ url: `${url}/fields/parent_id/options`, params: { record: '9' } }),
            ),
        );
        const trigger = screen.getByRole('button', { name: 'Parent' });
        expect(trigger.textContent).toContain('Rust');
        expect(screen.getByRole('button', { name: 'Clear' }).classList).toContain('end-9');
        // It looks like the other inputs: their boundary, on the card, and on the surface under it in dark mode.
        expect(trigger.classList).toContain('border-input');
        expect(trigger.classList).toContain('bg-card');
        expect(trigger.classList).toContain('dark:bg-transparent');
        expect(trigger.classList).not.toContain('dark:bg-input/30');
        fireEvent.click(trigger);
        const tree = await screen.findByRole('tree', { name: 'Parent' });
        // The branches above the chosen record start expanded, and the others collapsed.
        expect(tree.textContent).toBe('EngineeringRustCulture');
        fireEvent.click(screen.getByRole('treeitem', { name: 'Culture' }));
        expect(onChange).toHaveBeenLastCalledWith('4');
        const clear = screen.getByRole('button', { name: 'Clear' });
        clear.focus();
        fireEvent.click(clear);
        expect(onChange).toHaveBeenLastCalledWith(null);
        expect(document.activeElement).toBe(trigger);
    });

    it("shows the chosen record's label on a View page, rather than its key", () => {
        const component = {
            component: 'TreeSelect',
            ...base,
            name: 'parent_id',
            label: 'Parent',
            relationship: { titleAttribute: 'name', preload: true },
        } as PresentedField;
        expect(isPresented(component)).toBe(true);
        render(<FieldValue component={component} value="2" optionLabel="Rust" />);
        expect(screen.getByText('Rust')).toBeTruthy();
        expect(screen.queryByText('2')).toBeNull();
    });
});
