import { describe, expect, it } from 'vitest';
import { formatDate, formatDay } from './formatted-date';

describe('formatDate', () => {
    it('writes a date in the locale it is given, whatever the browser’s', () => {
        const date = formatDate('2026-03-04', { format: 'date', locale: 'vi' });
        expect(date?.text).toBe(new Date('2026-03-04').toLocaleString('vi', { dateStyle: 'medium', timeZone: 'UTC' }));
        const now = Date.parse('2026-03-04T12:00:00Z');
        expect(formatDate('2026-03-01T12:00:00Z', { format: 'since', locale: 'vi', now })?.text).toBe(
            new Intl.RelativeTimeFormat('vi', { numeric: 'auto' }).format(-3, 'day'),
        );
    });

    it('shows a calendar date as the day it names', () => {
        const date = formatDate('2026-03-04', { format: 'date' });
        expect(date?.machine).toBe('2026-03-04');
        expect(date?.text).toBe(
            new Date('2026-03-04').toLocaleString(undefined, { dateStyle: 'medium', timeZone: 'UTC' }),
        );
    });

    it('shows how long ago a moment was', () => {
        const now = Date.parse('2026-03-04T12:00:00Z');
        expect(formatDate('2026-03-01T12:00:00Z', { format: 'since', now })?.text).toBe(
            new Intl.RelativeTimeFormat(undefined, { numeric: 'auto' }).format(-3, 'day'),
        );
    });

    it('counts a wall time from the offset that its zone has then, across a daylight saving change', () => {
        const now = Date.parse('2026-04-07T08:00:00Z');
        const since = (value: string) =>
            formatDate(value, { format: 'since', locale: 'en', timeZone: 'America/New_York', now })?.text;
        expect(since('2026-03-08T03:30:00')).toBe('Mar 8');
        expect(since('2026-03-08T04:30:00')).toBe('4 weeks ago');
    });

    it('shows the day of a moment more than 30 days away, with its year when it isn’t this one', () => {
        const now = Date.parse('2026-12-26T12:00:00Z');
        const since = (value: string) =>
            formatDate(value, { format: 'since', locale: 'en', timeZone: 'Asia/Ho_Chi_Minh', now })?.text;
        expect(since('2026-11-26T12:00:00Z')).toBe('4 weeks ago');
        expect(since('2026-11-26T11:59:59Z')).toBe('Nov 26');
        expect(since('2026-11-11T20:00:00Z'), 'on the panel’s day').toBe('Nov 12');
        expect(since('2026-11-11')).toBe('Nov 11');
        expect(since('2026-11-11T23:30:00')).toBe('Nov 11');
        expect(since('2025-12-01T12:00:00Z')).toBe('Dec 1, 2025');
        expect(since('2027-01-25T12:00:00Z')).toBe('in 4 weeks');
        expect(since('2027-03-01T12:00:00Z')).toBe('Mar 1, 2027');
        expect(
            formatDate('2026-11-11T20:00:00Z', { format: 'since', locale: 'vi', timeZone: 'UTC', now }),
        ).toMatchObject({ text: '11 thg 11', machine: '2026-11-11T20:00:00.000Z' });
    });

    it('shows a moment in the time zone it is given, whatever the browser’s', () => {
        const options = { dateStyle: 'medium', timeStyle: 'short', timeZone: 'Asia/Ho_Chi_Minh' } as const;
        const date = formatDate('2026-03-04T20:00:00Z', { format: 'dateTime', timeZone: 'Asia/Ho_Chi_Minh' });
        expect(date?.text).toBe(new Date('2026-03-04T20:00:00Z').toLocaleString(undefined, options));
        expect(date?.machine).toBe('2026-03-04T20:00:00.000Z');
        const day = formatDate('2026-03-04', { format: 'date', timeZone: 'America/Los_Angeles' });
        expect(day?.text, 'a calendar date keeps its day in any zone').toBe(
            new Date('2026-03-04').toLocaleString(undefined, { dateStyle: 'medium', timeZone: 'UTC' }),
        );
    });

    it('shows a wall time’s clock in any zone, and how long ago it was in the panel’s', () => {
        const options = { dateStyle: 'medium', timeStyle: 'short', timeZone: 'UTC' } as const;
        const wall = formatDate('2026-03-04T09:30:00', { format: 'dateTime', timeZone: 'Asia/Ho_Chi_Minh' });
        expect(wall?.text).toBe(new Date('2026-03-04T09:30:00Z').toLocaleString(undefined, options));
        expect(wall?.machine).toBe('2026-03-04T09:30:00');
        const now = Date.parse('2026-03-04T04:30:00Z');
        expect(formatDate('2026-03-04T09:30:00', { format: 'since', timeZone: 'Asia/Ho_Chi_Minh', now })?.text).toBe(
            new Intl.RelativeTimeFormat(undefined, { numeric: 'auto' }).format(-2, 'hour'),
        );
    });

    it('writes the date and the time at the lengths it is given', () => {
        const date = formatDate('2026-03-04T20:00:00Z', {
            format: 'dateTime',
            timeZone: 'UTC',
            dateStyle: 'long',
            timeStyle: 'medium',
        });
        expect(date?.text).toBe(
            new Date('2026-03-04T20:00:00Z').toLocaleString(undefined, {
                dateStyle: 'long',
                timeStyle: 'medium',
                timeZone: 'UTC',
            }),
        );
        expect(formatDate('2026-03-04T20:00:00Z', { format: 'time', timeZone: 'UTC', timeStyle: 'full' })?.text).toBe(
            new Date('2026-03-04T20:00:00Z').toLocaleString(undefined, { timeStyle: 'full', timeZone: 'UTC' }),
        );
    });

    it('writes a time of day as the locale writes a time, with its seconds only at a longer style, in any zone', () => {
        const options = { format: 'time', timeZone: 'Asia/Ho_Chi_Minh' } as const;
        expect(formatDate('18:30:00', { ...options, locale: 'en' })).toEqual({
            text: '6:30 PM',
            machine: '18:30:00',
            full: '6:30 PM',
        });
        expect(formatDate('18:30:00', { ...options, locale: 'vi' })?.text).toBe('18:30');
        expect(formatDate('18:30', { ...options, locale: 'en' })?.text).toBe('6:30 PM');
        expect(formatDate('18:30:15', { ...options, locale: 'en', timeStyle: 'medium' })?.text).toBe('6:30:15 PM');
        expect(formatDate('18:30:15', { ...options, locale: 'en', timeStyle: 'full' })?.text, 'no zone to name').toBe(
            '6:30:15 PM',
        );
        expect(formatDate('18:30:00', { format: 'since', locale: 'en' })?.text).toBe('6:30 PM');
        expect(formatDate('25:00', options)).toBeNull();
    });

    it('formats nothing that isn’t a date', () => {
        expect(formatDate('soon', { format: 'dateTime' })).toBeNull();
    });
});

describe('formatDay', () => {
    const zone = { locale: 'en', timeZone: 'Asia/Ho_Chi_Minh', now: Date.parse('2026-06-01T00:00:00Z') };

    it('writes the year only when it is another one, on the day that the zone or the value names', () => {
        expect(formatDay('2026-12-13T20:00:00Z', zone)?.text).toBe('Dec 14');
        expect(formatDay('2026-12-13', zone)?.text).toBe('Dec 13');
        expect(formatDay('2026-12-13T23:30:00', zone)?.text).toBe('Dec 13');
        expect(formatDay('2027-01-02', zone)?.text).toBe('Jan 2, 2027');
        expect(formatDay('2026-12-31T20:00:00Z', zone)?.text).toBe('Jan 1, 2027');
    });

    it('has none for a time of day', () => {
        expect(formatDay('18:30:00', zone)).toBeNull();
        expect(formatDay('soon', zone)).toBeNull();
    });
});
