// @vitest-environment jsdom
import type { FusedGroup } from '@halogenhq/core';
import { cleanup } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { rowColumns } from '@/components/layouts/fused-group';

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

describe('FusedGroupLayout', () => {
    it('keeps its fields on one row of its widest count, with no container steps', () => {
        expect(rowColumns(group)).toEqual({ default: 3 });
        expect(rowColumns({ ...group, columns: {} })).toEqual({ default: 2 });
    });
});
