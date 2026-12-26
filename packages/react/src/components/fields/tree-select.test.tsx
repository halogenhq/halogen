// @vitest-environment jsdom
import { isPresented, type PresentedField } from '@halogenhq/core';
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { FieldValue } from '@/components/entries/field-value';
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
        render(<FieldValue component={component} value="2" optionLabel="Rust" />);
        expect(screen.getByText('Rust')).toBeTruthy();
        expect(screen.queryByText('2')).toBeNull();
    });
});
