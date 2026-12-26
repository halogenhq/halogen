// @vitest-environment jsdom
import { isPresented, type PresentedField } from '@halogenhq/core';
import { screen } from '@testing-library/svelte';
import { cleanup, draw } from '@/test/draw.svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { part } from '@/test/parts';
import FieldValue from '@/components/entries/field-value.svelte';
import { base } from '@/test/fields';
afterEach(() => {
    cleanup();
    if (vi.isFakeTimers()) vi.runOnlyPendingTimers();
    vi.restoreAllMocks();
    vi.useRealTimers();
});

describe('TreeSelectField', () => {
    it("shows the chosen record's label on a View page, rather than its key", () => {
        const component = {
            component: 'TreeSelect',
            ...base,
            name: 'parent_id',
            label: 'Parent',
            relationship: { titleAttribute: 'name', preload: true },
        } as PresentedField;
        expect(isPresented(component)).toBe(true);
        draw(() => part(FieldValue, { component, value: '2', optionLabel: 'Rust' }));
        expect(screen.getByText('Rust')).toBeTruthy();
        expect(screen.queryByText('2')).toBeNull();
    });
});
