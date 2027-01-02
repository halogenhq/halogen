import { describe, expect, it } from 'vitest';
import type { Column } from './contract.gen';
import { summarizeRecords } from './record-summaries';

const base = { label: 'Fee', sortable: false, searchable: false, toggleable: false };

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

    it("order a bar's and an input's decimals by value, though they come as text", () => {
        const stock = column('stock', { component: 'ProgressColumn', summarizers: [{ kind: 'range' }] });
        const price = column('price', {
            component: 'TextInputColumn',
            inputMode: 'decimal',
            summarizers: [{ kind: 'range' }],
        });
        const records = [
            { stock: '9.50', price: '9.50' },
            { stock: '80.00', price: '80.00' },
        ];
        const range = { min: '9.50', max: '80.00' };
        expect(summarizeRecords([stock, price], records)).toEqual({ stock: { range }, price: { range } });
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
