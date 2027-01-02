import { describe, expect, it } from 'vitest';
import type { Column, RecordGroup } from './contract.gen';
import type { MessageKey, Replacements } from './i18n';
import { groupSummaryPlace, summarizers, summaryTexts } from './table-summary';

const t = (key: MessageKey) => key;

const base = { label: 'Fee', sortable: false, searchable: false, toggleable: false };

const fee = {
    ...base,
    component: 'TextColumn',
    name: 'fee',
    numeric: { currency: 'EUR' },
    summarizers: [{ kind: 'sum', label: 'Total fees' }, { kind: 'average' }, { kind: 'count' }, { kind: 'range' }],
} as Column;

describe('table summaries', () => {
    it("are a text, an icon, a progress and an input column's alone", () => {
        const title = { ...base, component: 'TextColumn', name: 'title' } as Column;
        const icon = {
            ...base,
            component: 'IconColumn',
            name: 'published',
            summarizers: [{ kind: 'count' }],
        } as Column;
        const color = { ...base, component: 'ColorColumn', name: 'tint', summarizers: [{ kind: 'count' }] } as Column;
        expect(summarizers(fee)).toHaveLength(4);
        expect(summarizers(title)).toEqual([]);
        expect(summarizers(icon)).toEqual([{ kind: 'count' }]);
        expect(summarizers(color)).toEqual([]);
        for (const component of ['ProgressColumn', 'TextInputColumn'])
            expect(summarizers({ ...icon, component } as Column)).toEqual([{ kind: 'count' }]);
    });

    it("write an input's numbers between its affixes, with every place of a decimal, and its text as it is", () => {
        const input = (props: object) =>
            ({
                ...base,
                component: 'TextInputColumn',
                name: 'price',
                summarizers: [{ kind: 'sum' }, { kind: 'range' }],
                ...props,
            }) as Column;
        const between = (key: MessageKey, values?: Replacements) =>
            key === 'table.summary.between' ? `${values?.min} to ${values?.max}` : key;
        const texts = (column: Column, sum: number | string, [min, max]: (number | string)[]) =>
            summaryTexts(column, { sum, range: { min, max } }, between, { locale: 'en' }).map((text) => text.value);
        expect(texts(input({ inputMode: 'decimal', prefix: '$' }), '1234.50', ['4.50', '1230.00'])).toEqual([
            '$1,234.50',
            '$4.50 to $1,230.00',
        ]);
        expect(texts(input({ type: 'number', suffix: 'min' }), 1246, [6, 1240])).toEqual([
            '1,246 min',
            '6 min to 1,240 min',
        ]);
        expect(texts(input({}), 0, ['0012', '0090'])[1]).toBe('0012 to 0090');
    });

    it("write a bar's numbers as the bar does", () => {
        const stock = {
            ...base,
            component: 'ProgressColumn',
            name: 'stock',
            maxValue: 100,
            summarizers: [{ kind: 'sum' }],
        } as Column;
        const sum = (value: number | string) => summaryTexts(stock, { sum: value }, t, { locale: 'en' })[0].value;
        expect(sum(1246)).toBe('1,246');
        expect(sum('1246.50')).toBe('1,246.5');
    });

    it("count an icon column's records of each value, in its order", () => {
        const published = {
            ...base,
            component: 'IconColumn',
            name: 'published',
            boolean: true,
            summarizers: [{ kind: 'count', icons: true }],
        } as Column;
        const values = {
            count: 1200,
            icons: [
                { value: true, count: 1000 },
                { value: false, count: 200 },
            ],
        };
        expect(summaryTexts(published, values, t, { locale: 'en' })).toEqual([
            {
                kind: 'count',
                key: 'count',
                label: 'table.summary.count',
                value: '1,200',
                named: false,
                icons: [
                    { value: true, count: '1,000' },
                    { value: false, count: '200' },
                ],
            },
        ]);
    });

    it('write each value as the column writes its values, under its own label or its kind', () => {
        const values = { sum: '3750.50', average: 1875.25, count: 2, range: { min: '1250.50', max: '2500.00' } };
        expect(summaryTexts(fee, values, t, { locale: 'en' })).toEqual([
            { kind: 'sum', key: 'sum', label: 'Total fees', value: '€3,750.50', named: true },
            { kind: 'average', key: 'average', label: 'table.summary.average', value: '€1,875.25', named: false },
            { kind: 'count', key: 'count', label: 'table.summary.count', value: '2', named: false },
            { kind: 'range', key: 'range', label: 'table.summary.range', value: 'table.summary.between', named: false },
        ]);
    });

    it('write a summary of no values as none, and a pinned locale over the page', () => {
        const pinned = {
            ...base,
            component: 'TextColumn',
            name: 'reading_time',
            suffix: ' min',
            summarizers: [{ kind: 'average', locale: 'de' }, { kind: 'sum' }],
        } as Column;
        expect(summaryTexts(pinned, { average: 7.5, sum: null }, t, { locale: 'en' })).toEqual([
            { kind: 'average', key: 'average', label: 'table.summary.average', value: '7,5 min', named: false },
            { kind: 'sum', key: 'sum', label: 'table.summary.sum', value: 'table.summary.none', named: false },
        ]);
    });

    it("write a custom summary's number as the column writes its values, and its text as it is", () => {
        const custom = {
            ...base,
            component: 'TextColumn',
            name: 'fee',
            numeric: { currency: 'EUR' },
            summarizers: [
                { kind: 'custom', name: 'unpaid', label: 'Unpaid' },
                { kind: 'custom', name: 'first_writer', label: 'First writer', plain: true },
            ],
        } as Column;
        expect(
            summaryTexts(custom, { custom: { unpaid: '1250.50', first_writer: 'An Pham' } }, t, { locale: 'en' }),
        ).toEqual([
            { kind: 'custom', key: 'customunpaid', label: 'Unpaid', value: '€1,250.50', named: true },
            { kind: 'custom', key: 'customfirst_writer', label: 'First writer', value: 'An Pham', named: true },
        ]);
        expect(summaryTexts(custom, {}, t, { locale: 'en' }).map((text) => text.value)).toEqual([
            'table.summary.none',
            'table.summary.none',
        ]);
    });

    it('write the range of a date column as its dates', () => {
        const published = {
            ...base,
            component: 'TextColumn',
            name: 'embargo_on',
            format: 'date',
            summarizers: [{ kind: 'range' }],
        } as Column;
        const between = (key: MessageKey, values?: Replacements) =>
            key === 'table.summary.between' ? `${values?.min} to ${values?.max}` : key;
        const range = { range: { min: '2026-11-01', max: '2026-11-20' } };
        const written = summaryTexts(published, range, between, { locale: 'en' });
        expect(written[0].value).toBe('Nov 1, 2026 to Nov 20, 2026');
    });
});

describe('groupSummaryPlace', () => {
    const [views, likes] = [{ name: 'views' }, { name: 'likes' }] as Column[];
    const group = { summaries: { views: {} } } as unknown as RecordGroup;

    it("is the group's heading for a single column or a collapsed group, and else a row", () => {
        expect(groupSummaryPlace(group, [views], false)).toBe('heading');
        expect(groupSummaryPlace(group, [views, likes], true)).toBe('heading');
        expect(groupSummaryPlace(group, [views, likes], false)).toBe('row');
    });

    it('is nowhere without a summary or a column in view', () => {
        expect(groupSummaryPlace(group, [], false)).toBeNull();
        expect(groupSummaryPlace({ summaries: {} }, [views], false)).toBeNull();
    });
});
