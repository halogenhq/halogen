import { describe, expect, it } from 'vitest';
import vector from '../../../conformance/vectors/imports.json';
import type { DateTimePicker } from './contract.gen';
import {
    nativeText,
    partsOf,
    steppedTimes,
    timeRuns,
    toWire,
    wireOf,
    withSeconds,
    zoneNote,
    calendarProps,
} from './date-time';

const date = { withoutTime: true } as DateTimePicker;
const wallTime = { withoutTimezone: true } as DateTimePicker;
const instant = {} as DateTimePicker;

describe('a date and time picker', () => {
    it('shows and writes a date, a wall time and an instant in its zone', () => {
        expect(partsOf('2026-12-02', date, 'UTC')).toEqual({ date: '2026-12-02', time: null });
        expect(wireOf({ date: '2026-12-02', time: null }, date, 'UTC')).toBe('2026-12-02');

        expect(partsOf('2026-12-02T17:05', wallTime, 'Asia/Ho_Chi_Minh')).toEqual({
            date: '2026-12-02',
            time: '17:05:00',
        });
        expect(wireOf({ date: '2026-12-02', time: '17:05' }, wallTime, 'Asia/Ho_Chi_Minh')).toBe('2026-12-02T17:05:00');

        expect(partsOf('2026-12-02T10:00:00.000Z', instant, 'Asia/Ho_Chi_Minh')).toEqual({
            date: '2026-12-02',
            time: '17:00:00',
        });
        expect(wireOf({ date: '2026-12-02', time: '17:00:00' }, instant, 'Asia/Ho_Chi_Minh')).toBe(
            '2026-12-02T10:00:00.000Z',
        );
    });

    it('writes nothing without a date, and a date picked without a time at midnight', () => {
        expect(wireOf({ date: null, time: '10:00:00' }, instant, 'UTC')).toBeNull();
        expect(wireOf({ date: '2026-12-02', time: null }, instant, 'UTC')).toBe('2026-12-02T00:00:00.000Z');
        expect(partsOf('', instant, 'UTC')).toEqual({ date: null, time: null });
        expect(partsOf('not a time', wallTime, 'UTC')).toEqual({ date: null, time: null });
    });

    it('takes the zone’s offset on each side of a daylight saving change', () => {
        const berlin = (day: string, time: string) => wireOf({ date: day, time }, instant, 'Europe/Berlin');
        expect(berlin('2026-03-28', '12:00:00')).toBe('2026-03-28T11:00:00.000Z');
        expect(berlin('2026-03-29', '03:30:00')).toBe('2026-03-29T01:30:00.000Z');
        // The hour that the clock skips lands an hour later, where the clock shows it.
        expect(berlin('2026-03-29', '02:30:00')).toBe('2026-03-29T01:30:00.000Z');
        expect(berlin('2026-10-25', '12:00:00')).toBe('2026-10-25T11:00:00.000Z');
        expect(partsOf('2026-03-29T01:30:00.000Z', instant, 'Europe/Berlin')).toEqual({
            date: '2026-03-29',
            time: '03:30:00',
        });
    });

    it.each(vector.cells.filter(({ field, cell }) => field.timezone && /^[\d-]+ [\d:]+$/.test(cell)))(
        'writes $name as the server reads it',
        ({ field, cell, reads }) => {
            const [day, time] = cell.split(' ');
            const written = wireOf({ date: day, time }, instant, field.timezone!);
            expect(Date.parse(written!)).toBe(Date.parse(reads!));
        },
    );

    it('keeps the moment of a date and time that nobody changed', () => {
        // The second 02:30 of the day, and a time behind a date.
        const [second, stored] = ['2026-10-25T01:30:00Z', '2026-12-02T10:00:00Z'];
        const shown = partsOf(second, instant, 'Europe/Paris');
        expect(shown).toEqual({ date: '2026-10-25', time: '02:30:00' });
        expect(wireOf(shown, instant, 'Europe/Paris', second)).toBe(second);
        expect(wireOf({ ...shown, time: '02:30' }, instant, 'Europe/Paris', second)).toBe(second);
        expect(wireOf({ ...shown, time: '02:45' }, instant, 'Europe/Paris', second)).toBe('2026-10-25T00:45:00.000Z');
        expect(wireOf(partsOf(stored, date, 'UTC'), date, 'UTC', stored)).toBe(stored);
        expect(wireOf({ date: '2026-12-03', time: null }, date, 'UTC', stored)).toBe('2026-12-03');
        expect(wireOf({ date: null, time: null }, date, 'UTC', stored)).toBeNull();
    });

    it('notes the offset of an instant’s zone alone', () => {
        const parts = { date: '2026-12-02', time: '10:00:00' };
        expect(zoneNote(date, parts, 'Asia/Ho_Chi_Minh', 'en')).toBeNull();
        expect(zoneNote(wallTime, parts, 'Asia/Ho_Chi_Minh', 'en')).toBeNull();
        expect(zoneNote(instant, parts, 'Asia/Ho_Chi_Minh', 'en')).toEqual({
            name: 'Asia/Ho_Chi_Minh',
            offset: 'GMT+7',
        });
        expect(zoneNote(instant, { date: '2026-07-01', time: '10:00:00' }, 'Europe/Berlin', 'en')?.offset).toBe(
            'GMT+2',
        );
    });

    it('lists the stepped times within the bounds', () => {
        expect(steppedTimes(30, '06:00:00', '07:30:00')).toEqual(['06:00:00', '06:30:00', '07:00:00', '07:30:00']);
        expect(steppedTimes(15)).toHaveLength(96);
        expect(withSeconds('17:05')).toBe('17:05:00');
        expect(withSeconds('17:05:09.250')).toBe('17:05:09');
    });

    it('reads and writes the browser’s own input in the zone', () => {
        expect(nativeText('2026-12-02T10:00:00.000Z', instant, 'Asia/Ho_Chi_Minh', 16)).toBe('2026-12-02T17:00');
        expect(nativeText('2026-12-02T17:05', wallTime, 'UTC', 19)).toBe('2026-12-02T17:05:00');
        expect(nativeText('2026-12-02T10:00:00.000Z', date, 'UTC', 10)).toBe('2026-12-02');
        expect(toWire('2026-12-02T17:00', false, 'Asia/Ho_Chi_Minh')).toBe('2026-12-02T10:00:00.000Z');
        expect(toWire('2026-12-02T17:00', true, 'Asia/Ho_Chi_Minh')).toBe('2026-12-02T17:00');
        expect(toWire('', false, 'UTC')).toBe('');
    });

    it('keeps the digits of a time in one run, apart from its day period', () => {
        const segments = (...items: [string, string][]) =>
            items.map(([type, text], index) => ({ key: `${index}`, type, text }));
        const runs = (...items: [string, string][]) =>
            timeRuns(segments(...items)).map((run) => [run.dir, run.segments.map(({ text }) => text).join('')]);
        const digits: [string, string][] = [
            ['hour', '09'],
            ['literal', ':'],
            ['minute', '30'],
        ];
        expect(runs(...digits)).toEqual([['ltr', '09:30']]);
        expect(runs(...digits, ['literal', ' '], ['dayPeriod', 'م'])).toEqual([
            ['ltr', '09:30'],
            [undefined, ' م'],
        ]);
        expect(runs(['dayPeriod', '오전'], ['literal', ' '], ...digits)).toEqual([
            [undefined, '오전 '],
            ['ltr', '09:30'],
        ]);
    });
});

it("gives the calendar the field's limits, and a zone to an instant alone", () => {
    const limits = { minDate: '2026-12-01', disabledDates: ['2026-12-24'], firstDayOfWeek: 1 };
    expect(calendarProps({ ...instant, ...limits } as DateTimePicker, 'Asia/Ho_Chi_Minh')).toEqual({
        min: '2026-12-01',
        max: undefined,
        unavailable: ['2026-12-24'],
        weekStartsOn: 1,
        closeOnSelect: true,
        timeZone: 'Asia/Ho_Chi_Minh',
    });
    expect(calendarProps({ ...date, disabledDates: [] }, 'UTC')).toMatchObject({
        unavailable: undefined,
        timeZone: undefined,
    });
    expect(calendarProps(wallTime, 'UTC').timeZone).toBeUndefined();
});
