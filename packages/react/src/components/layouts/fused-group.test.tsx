// @vitest-environment jsdom
import type { Component, FusedGroup } from '@halogenhq/core';
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { FormRenderer } from '@/components/form/form-renderer';
import { rowColumns } from '@/components/layouts/fused-group';
import { useFormStore } from '@/hooks/use-form-store';

afterEach(cleanup);

const group: FusedGroup = {
    label: 'Postal code and city',
    // A bare count reaches the schema as its container steps, which a fused control never takes.
    columns: { default: 1, md: 2, '2xl': 3 },
    children: [
        { component: 'TextInput', name: 'postal_code', label: 'Postal code', required: false },
        {
            component: 'TextInput',
            name: 'city',
            label: 'City',
            required: true,
            columnSpan: { default: 2 },
        },
    ],
};

function Form() {
    const components = [{ component: 'FusedGroup', ...group }] as Component[];
    return <FormRenderer store={useFormStore({ components, operation: 'create' })} resourceUrl="/admin/venues" />;
}

describe('FusedGroupLayout', () => {
    it('keeps its fields on one row of its widest count, with no container steps', () => {
        expect(rowColumns(group)).toEqual({ default: 3 });
        expect(rowColumns({ ...group, columns: {} })).toEqual({ default: 2 });
    });

    it("joins its fields' controls under its legend, each named by its own label", async () => {
        render(<Form />);
        const city = await screen.findByRole('textbox', { name: 'City' });
        const box = city.closest('[data-slot="fused-group"]');
        expect(box?.className).toContain('fused-group');
        expect(screen.getByRole('group', { name: 'Postal code and city' })).toBeTruthy();
        const grid = box?.querySelector<HTMLElement>('[data-slot="grid"]');
        expect(grid?.getAttribute('style')).toContain('repeat(3, minmax(0, 1fr))');
        expect(grid?.getAttribute('style')).not.toContain('repeat(1,');
    });
});
