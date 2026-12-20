import { describe, expect, it } from 'vitest';
import type { Column } from './contract.gen';
import type { MessageKey, Replacements } from './i18n';
import { summarizeRecords, summarizers, summaryTexts } from './table-summary';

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
    it("are a text column's and an icon column's alone", () => {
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
            { kind: 'sum', label: 'Total fees', value: '€3,750.50', named: true },
            { kind: 'average', label: 'table.summary.average', value: '€1,875.25', named: false },
            { kind: 'count', label: 'table.summary.count', value: '2', named: false },
            { kind: 'range', label: 'table.summary.range', value: 'table.summary.between', named: false },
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
            { kind: 'average', label: 'table.summary.average', value: '7,5 min', named: false },
            { kind: 'sum', label: 'table.summary.sum', value: 'table.summary.none', named: false },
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

describe('the summaries of the records that a client-side table holds', () => {
    const column = (name: string, props: object) =>
        ({ ...base, component: 'TextColumn', name, summarizers: [], ...props }) as Column;
    const every = [{ kind: 'sum' }, { kind: 'average' }, { kind: 'count' }, { kind: 'range' }];

    it('sum decimals exactly and average them at their scale, half away from zero', () => {
        const fee = column('fee', { numeric: { currency: 'EUR' }, summarizers: every });
        const records = [{ fee: '0.10' }, { fee: '0.20' }, { fee: null }, { fee: '0.05' }];
        expect(summarizeRecords([fee], records)).toEqual({
            fee: { sum: '0.35', average: '0.12', count: 3, range: { min: '0.05', max: '0.20' } },
        });
        expect(summarizeRecords([fee], [{ fee: '-0.05' }, { fee: '-0.10' }]).fee.average).toBe('-0.08');
    });

    it('keep a whole number past what a JavaScript number holds as text, and average whole numbers as a float', () => {
        const views = column('views', { summarizers: every });
        const records = [{ views: '9007199254740993' }, { views: 1 }];
        expect(summarizeRecords([views], records).views).toEqual({
            sum: '9007199254740994',
            average: 4503599627370497,
            count: 2,
            range: { min: 1, max: '9007199254740993' },
        });
        expect(summarizeRecords([views], [{ views: 2 }, { views: 3 }]).views).toMatchObject({ sum: 5, average: 2.5 });
    });

    it('give none of no values but a count and a sum of nothing', () => {
        const seats = column('capacity', { summarizers: every });
        expect(summarizeRecords([seats], [{ capacity: null }])).toEqual({
            capacity: { sum: 0, average: null, count: 0, range: { min: null, max: null } },
        });
    });

    it('order dates by time and text without case', () => {
        const held = column('held_at', { format: 'dateTime', summarizers: [{ kind: 'range' }] });
        const city = column('city', { summarizers: [{ kind: 'range' }] });
        const records = [
            { held_at: '2026-11-20T18:00:00+07:00', city: 'hanoi' },
            { held_at: '2026-11-20T12:00:00Z', city: 'Da Nang' },
        ];
        expect(summarizeRecords([held, city], records)).toEqual({
            held_at: { range: { min: '2026-11-20T18:00:00+07:00', max: '2026-11-20T12:00:00Z' } },
            city: { range: { min: 'Da Nang', max: 'hanoi' } },
        });
    });

    it("count an icon column's records of each value that it draws an icon for", () => {
        const where = {
            ...base,
            component: 'IconColumn',
            name: 'format',
            icons: [
                { value: 'streamed', icon: 'video' },
                { value: 'in_room', icon: 'users' },
            ],
            summarizers: [{ kind: 'count', icons: true }],
        } as Column;
        const records = [{ format: 'streamed' }, { format: 'in_room' }, { format: 'streamed' }, { format: null }];
        expect(summarizeRecords([where], records)).toEqual({
            format: {
                count: 3,
                icons: [
                    { value: 'streamed', count: 2 },
                    { value: 'in_room', count: 1 },
                ],
            },
        });
    });

    it('leave out the columns that summarize nothing', () => {
        expect(summarizeRecords([column('title', {})], [{ title: 'A' }])).toEqual({});
    });
});
