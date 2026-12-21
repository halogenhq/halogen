import { describe, expect, it } from 'vitest';
import {
    comparisonChange,
    comparisonMessage,
    formatBucket,
    isChartEmpty,
    isPartialBucket,
    statRangeMessage,
} from './chart';
import type { Chart } from './contract.gen';

const chart = (overrides: Partial<Chart>): Chart => ({ type: 'bar', labels: [], datasets: [], ...overrides });

describe('formatBucket', () => {
    it('shows a day, a week, a month and a year as the calendar day they start on, whatever the zone', () => {
        const options = { locale: 'en-US', timeZone: 'Pacific/Honolulu' };
        expect(formatBucket('2026-12-03', { ...options, interval: 'day' })).toBe('Dec 3');
        expect(formatBucket('2026-11-30', { ...options, interval: 'week' })).toBe('Nov 30');
        expect(formatBucket('2026-12-01', { ...options, interval: 'month' })).toBe('Dec 2026');
        expect(formatBucket('2026-01-01', { ...options, interval: 'year' })).toBe('2026');
        expect(formatBucket('2026-12-03', { interval: 'day', ...options, style: 'long' })).toBe('Dec 3, 2026');
        expect(formatBucket('2026-12-01', { interval: 'month', ...options, style: 'long' })).toBe('December 2026');
    });

    it("shows an hour and a minute in the page's time zone", () => {
        const options = { locale: 'en-US', timeZone: 'Asia/Ho_Chi_Minh' };
        expect(formatBucket('2026-12-03T10:00:00Z', { ...options, interval: 'hour' })).toBe('Dec 3, 5 PM');
        expect(formatBucket('2026-12-03T10:30:00Z', { ...options, interval: 'minute' })).toBe('5:30 PM');
        expect(formatBucket('2026-12-03T10:30:00Z', { interval: 'minute', ...options, style: 'long' })).toBe(
            'Dec 3, 2026, 5:30 PM',
        );
    });

    it('writes the label in the locale', () => {
        expect(formatBucket('2026-12-03', { interval: 'day', locale: 'vi' })).toBe('3 thg 12');
    });

    it("leaves a label that isn't a trend's bucket as it is", () => {
        expect(formatBucket('News', { interval: null })).toBe('News');
        expect(formatBucket('News', { interval: 'day' })).toBe('News');
        expect(formatBucket('2026-12-03', { interval: 'hour' })).toBe('2026-12-03');
    });
});

describe('isPartialBucket', () => {
    it('marks the last bucket of a partial trend alone', () => {
        const trend = chart({ labels: ['2026-12-01', '2026-12-02'], partial: true });
        expect([0, 1].map((index) => isPartialBucket(trend, index))).toEqual([false, true]);
        expect(isPartialBucket({ ...trend, partial: false }, 1)).toBe(false);
    });
});

describe('isChartEmpty', () => {
    it('reads values of a chart by label, and points of a scatter or bubble chart', () => {
        expect(isChartEmpty(chart({}))).toBe(true);
        expect(isChartEmpty(chart({ labels: ['a'], datasets: [{ label: 'A', data: [1] }] }))).toBe(false);
        expect(isChartEmpty(chart({ type: 'scatter', datasets: [{ label: 'A', points: [] }] }))).toBe(true);
        expect(
            isChartEmpty(chart({ type: 'bubble', datasets: [{ label: 'A', points: [{ x: 1, y: 2, r: 3 }] }] })),
        ).toBe(false);
    });
});

describe('comparisonChange', () => {
    it('signs the change as a percentage, and says which way it went', () => {
        expect(comparisonChange({ change: 0.12, days: 30 }, { locale: 'en-US' })).toEqual({
            text: '+12%',
            direction: 'up',
        });
        expect(comparisonChange({ change: -0.255, days: 30 }, { locale: 'en-US' })).toEqual({
            text: '-25.5%',
            direction: 'down',
        });
        expect(comparisonChange({ change: 0, days: 30 }, { locale: 'en-US' })).toEqual({
            text: '0%',
            direction: 'flat',
        });
        expect(comparisonChange({ change: null, days: 30 })).toBeNull();
    });
});

describe('statRangeMessage', () => {
    it('reads the last days, the month so far and the year so far', () => {
        expect(statRangeMessage('7d')).toEqual({ key: 'widgets.stats.ranges.days', replacements: { count: 7 } });
        expect(statRangeMessage('mtd')).toEqual({ key: 'widgets.stats.ranges.month_to_date', replacements: {} });
        expect(statRangeMessage('ytd')).toEqual({ key: 'widgets.stats.ranges.year_to_date', replacements: {} });
        expect(statRangeMessage('07d')).toBeNull();
    });
});

describe('comparisonMessage', () => {
    it('compares with as many days before, or with the same stretch of the month or the year before', () => {
        const comparison = { change: 0.12, days: 21 };
        expect(comparisonMessage(comparison)).toEqual({ key: 'widgets.stats.compared', replacements: { count: 21 } });
        expect(comparisonMessage(comparison, '7d')).toEqual({
            key: 'widgets.stats.compared',
            replacements: { count: 21 },
        });
        expect(comparisonMessage(comparison, 'mtd')).toEqual({ key: 'widgets.stats.compared_month', replacements: {} });
        expect(comparisonMessage(comparison, 'ytd')).toEqual({ key: 'widgets.stats.compared_year', replacements: {} });
    });
});
