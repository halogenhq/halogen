import { screen, waitFor, within } from '@testing-library/dom';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { formPage } from './form-page';
import { blur, click, described, find, get, labelled, layOutInputGroups, press, said, type } from './harness';
import type { Mount } from './scene';

const picker = { component: 'DateTimePicker', inputWidth: '10rem' };
const native = { ...picker, native: true };
const bounds = { minDate: '2026-01-01', maxDate: '2026-12-31' };

const input = () => labelled('Title');
const commit = async (label: string, to: string) => {
    const date = await labelled(label);
    await type(date, to);
    await press(date, 'Enter');
};
const pick = async (day: RegExp) => click(await get('gridcell', day));

export type DatesOptions = {
    // Renders each case's scene.
    mount: Mount;
};

// Registers a Vitest test for each way that a user fills in a date or a time, with the browser's own input or the
// panel's, in the zone that the field or the panel shows. A test reads the instant as the form's save sends it, and
// fails as `runCorpus`'s do, on a console error or an axe violation.
export function runDates({ mount }: DatesOptions): void {
    describe('a date', { timeout: 20_000 }, () => {
        const form = formPage(mount);
        const inZone = (timezone: string) => ({ props: { page: { panel: { timezone } } } });

        describe("in the browser's own input", () => {
            it('shows an instant in local time and writes it in UTC, or null when empty', async () => {
                await form.field(native, '2026-12-02T03:30:15Z', inZone('Asia/Ho_Chi_Minh'));
                expect((await input()).value).toBe('2026-12-02T10:30:15');
                await type(await input(), '2026-12-04T10:30:15');
                expect(await form.written()).toBe('2026-12-04T03:30:15.000Z');
                await type(await input(), '');
                expect(await form.written()).toBeNull();
                await form.set({ title: '2027-01-05T01:00:30Z' });
                await waitFor(async () => expect((await input()).value).toBe('2027-01-05T08:00:30'));
                await form.audit();
            });

            it('writes a date without a time as it is, within its bounds', async () => {
                await form.field({ ...native, ...bounds, withoutTime: true }, '2026-12-02');
                const date = await input();
                expect([date.type, date.min, date.max, date.value]).toEqual([
                    'date',
                    '2026-01-01',
                    '2026-12-31',
                    '2026-12-02',
                ]);
                await type(date, '2026-12-04');
                expect(await form.written()).toBe('2026-12-04');
                await type(date, '');
                expect(await form.written()).toBeNull();
            });

            it("shows an instant in the field's time zone, without seconds when it asks", async () => {
                const zone = { timezone: 'Asia/Ho_Chi_Minh', withoutSeconds: true };
                await form.field({ ...native, ...zone }, '2026-12-02T03:30:15Z');
                const date = await input();
                expect([date.value, date.step]).toEqual(['2026-12-02T10:30', '60']);
                await find({ text: 'GMT+7' });
                await type(date, '2026-12-02T11:00');
                expect(await form.written()).toBe('2026-12-02T04:00:00.000Z');
                await form.audit();
            });

            it("writes a wall time at the zone's offset on its date, across daylight saving", async () => {
                await form.field({ ...native, timezone: 'America/New_York' });
                await type(await input(), '2026-03-08T03:30:00');
                expect(await form.written()).toBe('2026-03-08T07:30:00.000Z');
                await type(await input(), '2026-11-01T12:00:00');
                expect(await form.written()).toBe('2026-11-01T17:00:00.000Z');
            });

            it('writes a wall time as it is, without a time zone', async () => {
                await form.field({ ...native, ...bounds, withoutTimezone: true }, '2026-12-02T10:30:15');
                const date = await input();
                expect(date.value).toBe('2026-12-02T10:30:15');
                expect([date.min, date.max]).toEqual(['2026-01-01T00:00:00', '2026-12-31T23:59:59']);
                expect(screen.queryByText(/GMT/)).toBeNull();
                await type(date, '2026-12-04T18:30');
                expect(await form.written()).toBe('2026-12-04T18:30');
            });

            it('bounds an instant by the start and the end of its dates in the zone it shows', async () => {
                await form.field({ ...native, ...bounds, timezone: 'Asia/Ho_Chi_Minh' });
                const { min, max } = await input();
                expect([min, max]).toEqual(['2026-01-01T00:00:00', '2026-12-31T23:59:59']);
            });

            it('shows a time, without seconds when it asks, and writes it or null when empty', async () => {
                await form.field({ component: 'TimePicker', native: true, withoutSeconds: true }, '18:30:00');
                const time = await input();
                expect([time.value, time.step]).toEqual(['18:30', '60']);
                await type(time, '09:15');
                expect(await form.written()).toBe('09:15');
                await type(time, '');
                expect(await form.written()).toBeNull();
            });
        });

        describe("in the panel's input", () => {
            it("writes a typed date at midnight in the field's zone, beside the zone's offset", async () => {
                await form.field({ ...picker, timezone: 'Asia/Ho_Chi_Minh' });
                await get('group', 'Time of Title');
                await find({ text: 'GMT+7' });
                expect(described(await input())).toContain('GMT+7');
                await commit('Title', '2026-12-02');
                expect(await form.written()).toBe('2026-12-01T17:00:00.000Z');
                await form.audit();
            });

            it('marks the date and each part of the time as the server refuses them', async () => {
                await form.field(picker);
                await form.refused({ title: 'Pick a start.' });
                const time = await get('group', 'Time of Title');
                const parts = within(time).getAllByRole('spinbutton');
                expect(parts).not.toHaveLength(0);
                for (const part of [await input(), time, ...parts]) {
                    expect(part.getAttribute('aria-invalid')).toBe('true');
                }
                expect(described(await input())).toContain('Pick a start.');
            });

            it('disables the date and each part of the time', async () => {
                await form.field({ ...picker, disabled: true });
                expect((await input()).disabled).toBe(true);
                const time = within(await get('group', 'Time of Title')).getAllByRole<HTMLInputElement>('spinbutton');
                expect(time.map(({ disabled }) => disabled)).toEqual(time.map(() => true));
            });

            it('picks a date in the calendar, which opens on the stored month and offers no disabled date', async () => {
                const dates = { withoutTime: true, disabledDates: ['2026-12-25'], firstDayOfWeek: 1 };
                await form.field({ ...picker, ...dates }, '2026-12-02');
                await click(await get('button', 'Choose a date for Title'));
                const month = within(await get('grid', 'December 2026'));
                const [weekday] = month.getAllByRole('columnheader');
                expect(weekday.getAttribute('aria-label') ?? said(weekday)).toMatch(/^Mo/);
                const christmas = await get('gridcell', /December 25, 2026/);
                expect(christmas.getAttribute('aria-disabled')).toBe('true');
                await form.audit();
                await pick(/December 4, 2026/);
                expect(await form.written()).toBe('2026-12-04');
            });

            it('opens its calendar on its whole box', async () => {
                await form.field({ ...picker, withoutTime: true }, '2026-12-02');
                const width = layOutInputGroups();
                await click(await get('button', 'Choose a date for Title'));
                const calendar = (await get('grid')).closest<HTMLElement>('[data-slot=date-picker-content]')!;
                expect(calendar.style.getPropertyValue('--anchor-width')).toBe(width);
            });

            it('says the format of a date, and goes to a birthday by its month and year', async () => {
                const birthday = { withoutTime: true, minDate: '1926-01-01', maxDate: '2026-12-31' };
                await form.field({ ...picker, ...birthday });
                const date = await input();
                expect([date.placeholder, described(date)]).toEqual(['MM/DD/YYYY', 'MM/DD/YYYY']);
                await click(await get('button', /^Choose a date/));
                const year = await get('combobox', 'Year');
                expect(within(year).getAllByRole('option')).toHaveLength(101);
                await type(year, '1988');
                await type(await get('combobox', 'Month'), '4');
                await pick(/April 12, 1988/);
                expect(await form.written()).toBe('1988-04-12');
            });

            it("lists the times that its minutes step allows on the locale's clock, and writes the one picked", async () => {
                const steps = { withoutTimezone: true, withoutSeconds: true, minutesStep: 15 };
                await form.field({ ...picker, ...steps }, '2026-12-02T10:30:00');
                const time = await get('combobox', 'Time of Title');
                expect(said(time)).toBe('10:30 AM');
                await click(time);
                const times = await screen.findAllByRole('option');
                expect(times).toHaveLength(96);
                expect(times.slice(0, 3).map(said)).toEqual(['12:00 AM', '12:15 AM', '12:30 AM']);
                await form.audit();
                await click(await get('option', '06:45 PM'));
                expect(await form.written()).toBe('2026-12-02T18:45:00');
            });

            it('lists the times that its step allows within its bounds', async () => {
                const steps = { minutesStep: 30, minTime: '09:00:00', maxTime: '11:00:00' };
                await form.field({ component: 'TimePicker', ...steps });
                await click(await input());
                const times = await screen.findAllByRole('option');
                expect(times.map(said)).toEqual(['09:00 AM', '09:30 AM', '10:00 AM', '10:30 AM', '11:00 AM']);
                await click(times[1]);
                expect(await form.written()).toBe('09:30:00');
            });

            it('steps each part of a time with the arrow keys', async () => {
                await form.field({ component: 'TimePicker', withoutSeconds: true }, '18:30:00');
                const time = within(await get('group', 'Title'));
                await press(time.getByRole('spinbutton', { name: /minute/i }), 'ArrowUp');
                expect(await form.written()).toBe('18:31');
                await form.audit();
            });

            it('clears to null', async () => {
                await form.field({ ...picker, withoutTime: true }, '2026-12-02');
                await commit('Title', '');
                expect(await form.written()).toBeNull();
            });

            it('names the zone of several fields once, after the last, and by field across a clock change', async () => {
                const berlin = { ...picker, required: false, timezone: 'Europe/Berlin' };
                const dates = [
                    { ...berlin, name: 'opens_at', label: 'Opens at' },
                    { ...berlin, name: 'closes_at', label: 'Closes at' },
                ];
                const opens_at = '2027-01-10T09:00:00Z';
                await form.show(dates, { record: { opens_at, closes_at: '2027-01-20T09:00:00Z' } });
                for (const name of ['Opens at', 'Closes at']) {
                    const input = await labelled(name);
                    await waitFor(() => expect(described(input)).toContain('GMT+1'));
                }
                expect(screen.getAllByText('GMT+1')).toHaveLength(1);
                await form.clear();
                await form.show(dates, { record: { opens_at, closes_at: '2027-07-20T09:00:00Z' } });
                await find({ text: 'Opens at: GMT+1' });
                await find({ text: 'Closes at: GMT+2' });
            });
        });

        describe('of a range', () => {
            const end = { ...picker, required: false, timezone: 'UTC', minutesStep: 15 };
            const range = (more: object = {}, ends: object = {}) => ({
                component: 'DateRangePicker',
                label: 'When',
                children: [
                    { ...end, ...ends, name: 'starts_at', label: 'Starts at' },
                    { ...end, ...ends, name: 'ends_at', label: 'Ends at' },
                ],
                ...more,
            });
            const evening = { starts_at: '2027-03-04T11:00:00Z', ends_at: '2027-03-04T14:00:00Z' };
            const empty = 'Enter both dates: Ends at is empty';

            // An empty range's calendar opens on the month of today.
            beforeEach(() => vi.useFakeTimers({ toFake: ['Date'], now: Date.parse('2027-03-01T12:00:00Z') }));
            afterEach(() => void vi.useRealTimers());

            it('labels the range and an input for each end, and picks both ends in one calendar', async () => {
                await form.show([range({ helperText: 'Venues book by the quarter hour.' })]);
                await get('group', 'When');
                await labelled('Ends at');
                expect(described(await labelled('Starts at'))).toContain('Venues book by the quarter hour.');
                await click(await get('button', 'Choose a date for Starts at'));
                await get('grid', 'March 2027');
                await form.audit();
                await pick(/March 2, 2027/);
                await pick(/March 4, 2027/);
                expect(await form.saved()).toEqual({
                    starts_at: '2027-03-02T00:00:00.000Z',
                    ends_at: '2027-03-04T00:00:00.000Z',
                });
            });

            it('opens the calendar from its end too, and reads a hidden label out alone', async () => {
                await form.show([range({ hiddenLabel: true })]);
                await get('group', 'When');
                await click(await get('button', 'Choose a date for Ends at'));
                await get('grid', 'March 2027');
            });

            it("writes each end's time from its own list of steps", async () => {
                await form.show([range()], { record: evening });
                await click(await get('combobox', 'Time of Ends at'));
                await click(await get('option', '03:45 PM'));
                expect(await form.saved()).toEqual({ ...evening, ends_at: '2027-03-04T15:45:00.000Z' });
            });

            it('keeps the moment of the end that nobody changed, where the clocks repeat its time', async () => {
                // The second 02:30 of the day in Paris.
                const night = { starts_at: '2026-10-24T10:00:00Z', ends_at: '2026-10-25T01:30:00Z' };
                await form.show([range({}, { timezone: 'Europe/Paris' })], { record: night });
                await commit('Starts at', '10/23/2026');
                expect(await form.saved()).toEqual({ ...night, starts_at: '2026-10-23T10:00:00.000Z' });
            });

            it("marks each end's date as read-only or disabled", async () => {
                for (const state of [{ readOnly: true }, { disabled: true }]) {
                    await form.show([range({}, state)], { record: evening });
                    for (const label of ['Starts at', 'Ends at']) {
                        const { readOnly, disabled } = await labelled(label);
                        expect('readOnly' in state ? readOnly : disabled, label).toBe(true);
                    }
                    const ends = within(await get('group', 'When'));
                    const parts = [...ends.getAllByRole('button'), ...ends.getAllByRole('combobox')];
                    expect(parts, 'a calendar button and a time for each end').toHaveLength(4);
                    if ('disabled' in state) {
                        for (const part of parts)
                            expect(part, part.getAttribute('aria-label')!).toHaveProperty('disabled', true);
                    }
                    await form.clear();
                }
            });

            it('clears both ends when either date is cleared', async () => {
                await form.show([range()], { record: evening });
                await commit('Ends at', '');
                expect(await form.saved()).toEqual({ starts_at: null, ends_at: null });
            });

            it('says that the other end is empty once the user leaves one end alone with a date', async () => {
                await form.show([range()]);
                await type(await labelled('Starts at'), '12/01/2026');
                expect(screen.queryByText(empty)).toBeNull();
                await blur(await labelled('Starts at'));
                await find({ text: empty });
                const last = await labelled('Ends at');
                expect([last.getAttribute('aria-invalid'), described(last)]).toEqual([
                    'true',
                    expect.stringContaining(empty),
                ]);
                expect((await labelled('Starts at')).getAttribute('aria-invalid')).not.toBe('true');
                await commit('Ends at', '12/05/2026');
                await waitFor(() => expect(screen.queryByText(empty)).toBeNull());
            });

            it("shows the server's error in place of its own, and the zone's offset once for both ends", async () => {
                await form.show([range({}, { timezone: 'Asia/Ho_Chi_Minh' })]);
                await form.refused({ ends_at: 'The end is required.' });
                await commit('Starts at', '12/01/2026');
                await find({ text: 'The end is required.' });
                expect(screen.queryByText(empty)).toBeNull();
                expect(screen.getAllByText('GMT+7')).toHaveLength(1);
                for (const label of ['Starts at', 'Ends at']) {
                    expect(described(await labelled(label))).toContain('GMT+7');
                }
            });
        });
    });
}
