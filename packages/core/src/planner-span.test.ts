import { describe, expect, it } from 'vitest';
import type { Planner } from './contract.gen';
import {
    drawnHours,
    drawnTimes,
    plannerDays,
    plannerKeyStep,
    plannerView,
    plannerViews,
    shadedTimes,
    startsIn,
} from './planner-span';

const HANOI = 'Asia/Ho_Chi_Minh';
const BERLIN = 'Europe/Berlin';

const visits: Planner = { start: 'starts_at', end: 'ends_at', row: 'room_id' };
const stays: Planner = { ...visits, withoutTime: true };

describe('the views', () => {
    it('leave the day out for a planner of dates, and open on the first unless the schema or the user says', () => {
        expect(plannerViews(visits)).toEqual(['day', 'week', 'month']);
        expect(plannerViews(stays)).toEqual(['week', 'month']);
        expect(plannerView(visits, {})).toBe('day');
        expect(plannerView(stays, {})).toBe('week');
        expect(plannerView({ ...visits, defaultView: 'month' }, {})).toBe('month');
        expect(plannerView({ ...visits, defaultView: 'month' }, { planner: 'week' })).toBe('week');
    });

    it('show a day, a week from its first day or a whole month', () => {
        expect(plannerDays('day', '2027-01-06', 1)).toEqual({ first: '2027-01-06', last: '2027-01-06' });
        expect(plannerDays('week', '2027-01-06', 1)).toEqual({ first: '2027-01-04', last: '2027-01-10' });
        expect(plannerDays('month', '2027-02-10', 1)).toEqual({ first: '2027-02-01', last: '2027-02-28' });
    });
});

describe('a record', () => {
    it("is drawn on the clock of the planner's zone", () => {
        const span = { start: '2027-01-06T02:00:00Z', end: '2027-01-06T03:30:00Z' };
        expect(drawnTimes(visits, span, HANOI)).toEqual({
            start: '2027-01-06T09:00:00',
            end: '2027-01-06T10:30:00',
            allDay: false,
        });
    });

    it('takes an hour without an end, and a day in a planner of dates', () => {
        const open = { start: '2027-01-06T09:00:00Z', end: null };
        expect(drawnTimes(visits, open, 'UTC').end).toBe('2027-01-06T10:00:00');
        const night = { start: '2027-01-06', end: null };
        expect(drawnTimes(stays, night, 'UTC')).toEqual({ start: '2027-01-06', end: '2027-01-07', allDay: true });
        expect(drawnTimes(stays, { ...night, end: '2027-01-08' }, 'UTC').end).toBe('2027-01-09');
    });

    it('keeps a length where the clocks go back over its end', () => {
        // 2:45 in summer to 2:15 in winter.
        const span = { start: '2026-10-25T00:45:00Z', end: '2026-10-25T01:15:00Z' };
        expect(drawnTimes(visits, span, BERLIN)).toEqual({
            start: '2026-10-25T02:45:00',
            end: '2026-10-25T03:00:00',
            allDay: false,
        });
    });

    it('starts in the days that the planner shows, by their own clock', () => {
        const day = plannerDays('day', '2027-01-06', 1);
        expect(startsIn(visits, { start: '2027-01-05T17:00:00Z', end: null }, day, HANOI)).toBe(true);
        expect(startsIn(visits, { start: '2027-01-05T17:00:00Z', end: null }, day, 'UTC')).toBe(false);
        expect(startsIn(visits, { start: '2027-01-06T17:00:00Z', end: null }, day, HANOI)).toBe(false);
    });
});

describe('the hours of a day', () => {
    const planner = { ...visits, hours: { from: '08:30', until: '18:00' } };
    const at = (start: string, end: string) => ({ start, end, allDay: false });

    it("are the planner's own, to the full hour, or the whole day", () => {
        expect(drawnHours(planner, '2027-01-06', [])).toEqual({ from: '08:00', until: '18:00' });
        expect(drawnHours(visits, '2027-01-06', [])).toEqual({ from: '00:00', until: '24:00' });
    });

    it('widen for what stands outside them that day', () => {
        const early = at('2027-01-06T06:45:00', '2027-01-06T07:30:00');
        const late = at('2027-01-06T18:30:00', '2027-01-06T19:15:00');
        expect(drawnHours(planner, '2027-01-06', [early, late])).toEqual({ from: '06:00', until: '20:00' });
        expect(drawnHours(planner, '2027-01-07', [early, late])).toEqual({ from: '08:00', until: '18:00' });
        const night = at('2027-01-05T22:00:00', '2027-01-07T01:00:00');
        expect(drawnHours(planner, '2027-01-06', [night])).toEqual({ from: '00:00', until: '24:00' });
        const untilMidnight = at('2027-01-05T22:00:00', '2027-01-06T00:00:00');
        expect(drawnHours(planner, '2027-01-06', [untilMidnight])).toEqual({ from: '08:00', until: '18:00' });
    });
});

describe('the time that a row is not free', () => {
    const week = plannerDays('week', '2027-01-06', 1);
    const leave = [
        { start: '2027-01-05T08:00:00Z', end: '2027-01-07T18:00:00Z' },
        { start: '2027-01-08T12:00:00Z', end: '2027-01-08T18:00:00Z' },
    ];

    it('is shaded as it is in a day', () => {
        expect(shadedTimes(visits, 'day', leave.slice(1), plannerDays('day', '2027-01-08', 1), HANOI)).toEqual([
            { start: '2027-01-08T19:00:00', end: '2027-01-09T01:00:00', allDay: false },
        ]);
    });

    it("is shaded in a week by the days that it takes whole, by the planner's hours", () => {
        const hours = { from: '08:00', until: '18:00' };
        expect(shadedTimes({ ...visits, hours }, 'week', leave, week, 'UTC')).toEqual([
            { start: '2027-01-05', end: '2027-01-08', allDay: true },
        ]);
        expect(shadedTimes(visits, 'week', leave, week, 'UTC')).toEqual([
            { start: '2027-01-06', end: '2027-01-07', allDay: true },
        ]);
    });

    it('is shaded until its last day in a planner of dates, in the days shown', () => {
        const closed = [{ start: '2026-12-20', end: '2027-01-05' }];
        expect(shadedTimes(stays, 'week', closed, week, 'UTC')).toEqual([
            { start: '2027-01-04', end: '2027-01-06', allDay: true },
        ]);
    });
});

it('steps by a quarter of an hour in a day and by days in the rest, by the reading direction', () => {
    expect(plannerKeyStep('ArrowRight', 'day', false)).toEqual({ minutes: 15 });
    expect(plannerKeyStep('ArrowLeft', 'day', false)).toEqual({ minutes: -15 });
    expect(plannerKeyStep('ArrowRight', 'day', true)).toEqual({ minutes: -15 });
    expect(plannerKeyStep('ArrowLeft', 'week', true)).toEqual({ days: 1 });
    expect(plannerKeyStep('ArrowRight', 'month', false)).toEqual({ days: 1 });
    expect(plannerKeyStep('a', 'day', false)).toBeNull();
});
