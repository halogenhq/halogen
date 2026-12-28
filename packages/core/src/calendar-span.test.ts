import { describe, expect, it } from 'vitest';
import {
    calendarZone,
    daysSlot,
    dayText,
    keyStep,
    movedSpan,
    periodTitle,
    placedSpan,
    resizedSpan,
    slotUrl,
    spanWords,
    spanWrite,
    startsWithin,
    steppedDate,
    takesDay,
    withSpan,
} from './calendar-span';
import type { Calendar, Records } from './contract.gen';

const HANOI = 'Asia/Ho_Chi_Minh';
const BERLIN = 'Europe/Berlin';

const events: Calendar = { start: 'starts_at', end: 'ends_at' };
const days: Calendar = { start: 'from', end: 'to', withoutTime: true };

describe('the period', () => {
    it('steps by the view, from the first of a month', () => {
        expect(steppedDate('month', '2027-01-31', 1)).toBe('2027-02-01');
        expect(steppedDate('agenda', '2027-01-31', -1)).toBe('2026-12-01');
        expect(steppedDate('week', '2026-12-28', 1)).toBe('2027-01-04');
        expect(steppedDate('day', '2027-03-01', -1)).toBe('2027-02-28');
    });

    it('is titled in the locale, a week from its first day', () => {
        expect(periodTitle('month', '2026-12-24', 0, 'en')).toBe('December 2026');
        expect(periodTitle('week', '2026-12-30', 0, 'en')).toBe('Dec 27, 2026 – Jan 2, 2027');
        expect(periodTitle('week', '2026-12-30', 1, 'en')).toBe('Dec 28, 2026 – Jan 3, 2027');
        expect(periodTitle('day', '2026-12-24', 1, 'en')).toBe('Thursday, December 24, 2026');
    });

    it('is titled by the calendar of the grid where the locale has its own', () => {
        expect(periodTitle('month', '2026-12-24', 6, 'fa')).toBe('دسامبر ۲۰۲۶');
    });
});

describe('a move', () => {
    it('takes the end along, on the clock of the zone', () => {
        const span = { start: '2026-12-28T11:00:00Z', end: '2026-12-28T14:00:00Z' };
        expect(spanWrite(events, span, movedSpan(events, span, { days: 2 }, HANOI))).toEqual({
            column: 'starts_at',
            body: { value: '2026-12-30T11:00:00.000Z', end: '2026-12-30T14:00:00.000Z' },
        });
        // Berlin's clocks go forward on 28 March 2027.
        expect(movedSpan(events, { start: '2027-03-27T18:00:00Z', end: null }, { days: 1 }, BERLIN)).toEqual({
            start: '2027-03-28T17:00:00.000Z',
            end: null,
        });
    });

    it('keeps a date a date', () => {
        expect(movedSpan(days, { start: '2026-12-31', end: '2027-01-01' }, { days: 1 }, HANOI)).toEqual({
            start: '2027-01-01',
            end: '2027-01-02',
        });
    });

    it('writes nothing for the same moment', () => {
        const span = { start: '2026-12-28T11:00:00Z', end: null };
        expect(spanWrite(events, span, { start: '2026-12-28T11:00:00.000Z', end: null })).toBeNull();
    });
});

describe('a resize', () => {
    it('writes the end alone, and stops at the start', () => {
        const span = { start: '2026-12-28T11:00:00Z', end: '2026-12-28T11:15:00Z' };
        const longer = resizedSpan(events, span, { minutes: 15 }, HANOI)!;
        expect(spanWrite(events, span, longer)).toEqual({
            column: 'ends_at',
            body: { value: '2026-12-28T11:30:00.000Z' },
        });
        expect(resizedSpan(events, span, { minutes: -15 }, HANOI)).toBeNull();
    });

    it('takes one day at least', () => {
        const span = { start: '2026-12-28', end: '2026-12-29' };
        expect(resizedSpan(days, span, { days: -1 }, HANOI)).toEqual({ start: '2026-12-28', end: '2026-12-28' });
        expect(resizedSpan(days, span, { days: -2 }, HANOI)).toBeNull();
    });
});

it('shows the write in the records at once', () => {
    const records = { data: [{ id: 1, starts_at: 'a', ends_at: 'b' }, { id: 2 }] } as unknown as Records;
    expect(withSpan(records, events, 'id', '1', { start: 'c', end: 'd' }).data).toEqual([
        { id: 1, starts_at: 'c', ends_at: 'd' },
        { id: 2 },
    ]);
});

describe('a selected slot', () => {
    it('fills in the start and the end of the create page', () => {
        const slot = { start: '2026-12-28T11:00:00Z', end: '2026-12-28T12:00:00Z' };
        const url = new URL(slotUrl('/admin/meetups/create', events, slot, HANOI), 'https://app.test');
        expect([...url.searchParams]).toEqual([
            ['fill[starts_at]', '2026-12-28T11:00:00Z'],
            ['fill[ends_at]', '2026-12-28T12:00:00Z'],
        ]);
    });

    it('starts in the morning on days alone', () => {
        expect(daysSlot(events, '2026-12-28', '2026-12-29', HANOI)).toEqual({
            start: '2026-12-28T02:00:00.000Z',
            end: '2026-12-29T03:00:00.000Z',
        });
        expect(daysSlot(days, '2026-12-28', '2026-12-29', HANOI)).toEqual({ start: '2026-12-28', end: '2026-12-29' });
    });
});

describe('the days of a record', () => {
    const party = { start: '2026-12-28T18:00:00Z', end: '2026-12-29T19:00:00Z' };

    it("are the zone's", () => {
        const taken = (zone: string) =>
            ['2026-12-28', '2026-12-29', '2026-12-30'].filter((day) => takesDay(events, party, day, zone));
        expect(taken('UTC')).toEqual(['2026-12-28', '2026-12-29']);
        expect(taken(HANOI)).toEqual(['2026-12-29', '2026-12-30']);
        expect(takesDay(events, { ...party, end: null }, '2026-12-29', 'UTC')).toBe(false);
    });

    it('are as they read for a date or a wall time, whatever the zone', () => {
        const wall: Calendar = { ...events, withoutTimezone: true };
        expect([events, wall, days].map((calendar) => calendarZone(calendar, HANOI))).toEqual([HANOI, 'UTC', 'UTC']);
        expect(takesDay(wall, { start: '2026-12-28T23:00:00', end: null }, '2026-12-28', 'UTC')).toBe(true);
        expect(takesDay(days, { start: '2026-12-28', end: '2026-12-29' }, '2026-12-29', 'UTC')).toBe(true);
    });

    it('are named by the midnight that a grid hands over', () => {
        expect(dayText(new Date('2026-12-27T17:00:00Z'), HANOI)).toBe('2026-12-28');
    });

    it('are read out, with the time where the calendar has one', () => {
        expect(spanWords(events, { ...party, end: null }, HANOI, 'en')).toMatch(
            /^Tuesday, December 29, 2026 at 1:00\sAM$/,
        );
        expect(spanWords(days, { start: '2026-12-28', end: '2026-12-29' }, 'UTC', 'en')).toBe(
            'Monday, December 28 – Tuesday, December 29, 2026',
        );
    });
});

describe("an event's place on the grid", () => {
    const event = {
        start: new Date('2026-12-28T00:00:00Z'),
        startStr: '2026-12-28T07:00:00+07:00',
        end: new Date('2026-12-30T00:00:00Z'),
        endStr: '2026-12-30T07:00:00+07:00',
    };

    it('is an instant, a wall time, or its first and last day', () => {
        expect(placedSpan(events, event)).toEqual({
            start: '2026-12-28T00:00:00.000Z',
            end: '2026-12-30T00:00:00.000Z',
        });
        expect(placedSpan({ ...events, withoutTimezone: true }, event).start).toBe('2026-12-28T07:00:00');
        expect(placedSpan(days, event)).toEqual({ start: '2026-12-28', end: '2026-12-29' });
        expect(placedSpan(days, { ...event, end: null }).end).toBeNull();
    });
});

describe('an arrow key', () => {
    it('moves a held record over days, or along the hours', () => {
        expect(keyStep('ArrowDown', 'month', false, false)).toEqual({ days: 7 });
        expect(keyStep('ArrowUp', 'agenda', false, false)).toEqual({ days: -1 });
        expect(keyStep('ArrowUp', 'week', true, false)).toEqual({ minutes: -15 });
        expect(keyStep('ArrowRight', 'week', true, false)).toEqual({ days: 1 });
        expect(keyStep('ArrowRight', 'week', true, true)).toEqual({ days: -1 });
        expect(keyStep('Home', 'week', true, false)).toBeNull();
    });

    it('stops at the days that show', () => {
        const week = { start: new Date('2026-12-28T00:00:00Z'), end: new Date('2027-01-04T00:00:00Z') };
        expect(startsWithin({ start: '2027-01-03T23:45:00Z', end: null }, week)).toBe(true);
        expect(startsWithin({ start: '2027-01-04T00:00:00Z', end: null }, week)).toBe(false);
    });
});
