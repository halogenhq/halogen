import { describe, expect, it } from 'vitest';
import type { Column } from './contract.gen';
import { isCustomColumn, isEditableColumn, isLazyColumn } from './table-columns';

const base = { sortable: false, searchable: false, toggleable: false };
const column = (component: string, props: object = {}) =>
    ({ ...base, component, name: 'x', label: 'X', ...props }) as Column;

describe('the column guards', () => {
    it('tell the editable built-ins from the others', () => {
        for (const component of ['ToggleColumn', 'CheckboxColumn', 'SelectColumn', 'TextInputColumn']) {
            expect(isEditableColumn(column(component))).toBe(true);
        }
        expect(isEditableColumn(column('TextColumn'))).toBe(false);
        expect(isEditableColumn(column('IconColumn'))).toBe(false);
    });

    it("tell a host's column by its marker", () => {
        expect(isCustomColumn(column('Sparkline', { custom: 'column', props: {} }))).toBe(true);
        expect(isCustomColumn(column('TextColumn'))).toBe(false);
    });

    it("tell a lazy column and a lazy host's column from the others", () => {
        for (const component of ['TextColumn', 'ImageColumn', 'SparklineColumn']) {
            expect(isLazyColumn(column(component, { lazy: true }))).toBe(true);
            expect(isLazyColumn(column(component))).toBe(false);
        }
        expect(isLazyColumn(column('Attendance', { custom: 'column', props: {}, lazy: true }))).toBe(true);
        expect(isLazyColumn(column('Attendance', { custom: 'column', props: {} }))).toBe(false);
        expect(isLazyColumn(column('IconColumn', { lazy: true }))).toBe(false);
    });
});
