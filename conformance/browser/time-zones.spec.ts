// The panel's time zone: the Hanoi newsroom reads its times in Hanoi's zone whatever the browser's, and a staff member
// away from it in their own (`src/admin/mod.rs`). From a New York browser, the admin, who sets no zone, reads the
// meetups' times in Hanoi time and picks a post's publication time in it; Dung Hoang, the board member in Berlin,
// reads the same times in Berlin time. It changes nothing.
import type { Page } from '@playwright/test';

import { expect, records, signIn, test } from './support';

test.use({ timezoneId: 'America/New_York', locale: 'en-US' });

/**
 * Each moment on the meetups list, its start or its end, in full, with the text that the browser writes for it in
 * `zone`. A date and time column shows the moment in full, the start with its weekday in the full date style; a time
 * column shows its full form on hover.
 */
async function moments(page: Page, zone: string) {
    await page.goto('/admin/forge/meetups');
    const times = records(page.getByRole('table', { name: 'Meetups', exact: true })).getByRole('time');
    await expect(times.first()).toBeVisible();
    return times.evaluateAll(
        (elements, zone) =>
            elements
                .filter((element) => element.getAttribute('datetime')?.includes('T'))
                .map((element) => {
                    const at = new Date(element.getAttribute('datetime') ?? '');
                    const shown = element.getAttribute('title') ?? element.textContent;
                    const dateStyle = /^\p{L}+day, /u.test(shown ?? '') ? 'full' : 'medium';
                    const format = (timeZone: string) =>
                        at.toLocaleString(undefined, { dateStyle, timeStyle: 'short', timeZone });
                    return { shown, expected: format(zone), browser: format('America/New_York') };
                }),
        zone,
    );
}

test("the newsroom's times read in Hanoi from any browser, and a staff member's in their own zone", async ({
    page,
    browser,
}) => {
    await signIn(page, 'admin');
    const hanoi = await moments(page, 'Asia/Ho_Chi_Minh');
    expect(hanoi.length, 'the seed has meetups').toBeGreaterThan(0);
    for (const moment of hanoi) {
        expect(moment.shown, 'a moment reads in Hanoi time').toBe(moment.expected);
        expect(moment.shown, "and not in the browser's").not.toBe(moment.browser);
    }

    // A picker without a zone of its own shows the panel's, which it names beside the input.
    await page.goto('/admin/forge/posts/create');
    await page.getByRole('checkbox', { name: 'Published', exact: true }).click();
    await page.getByLabel('Published at', { exact: true }).waitFor();
    await page.getByText('GMT+7', { exact: true }).hover();
    await expect(page.getByRole('tooltip'), "the post's picker reads Hanoi time").toHaveText('Asia/Ho_Chi_Minh');

    const context = await browser.newContext({ timezoneId: 'America/New_York', locale: 'en-US' });
    const board = await context.newPage();
    await signIn(board, 'viewer');
    const berlin = await moments(board, 'Europe/Berlin');
    expect(berlin.map((moment) => moment.shown), 'the board member in Berlin reads Berlin time').toEqual(
        berlin.map((moment) => moment.expected),
    );
    await context.close();
});
