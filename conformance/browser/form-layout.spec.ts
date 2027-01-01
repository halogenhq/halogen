// How The Forge's forms and titles lay out: a meetup's Agenda, a table repeater that stacks on a phone, and its
// Speakers, whose new item isn't numbered twice; a post's title beside its actions and an open discussion; and the rows
// of checkboxes and radios, and the menu of merge tags, under a thumb. It writes nothing.
import type { Locator } from '@playwright/test';

import { expect, staff, test } from './support';

test.use({ storageState: staff('admin') });

const box = async (locator: Locator) => (await locator.boundingBox())!;

test("a meetup's Agenda stacks on a phone with every field in reach, and a new speaker isn't numbered twice", async ({
    page,
}) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto('/admin/forge/meetups/6/edit');

    const agenda = page.getByRole('group', { name: 'Agenda' }).first().locator('table');
    await agenda.scrollIntoViewIfNeeded();
    const title = agenda.getByRole('textbox', { name: /Title/ }).first();
    expect((await box(title)).width, 'the unsized Title keeps a usable width').toBeGreaterThan(150);
    expect(
        await agenda.evaluate((table) => table.parentElement!.scrollWidth - table.parentElement!.clientWidth),
        'and nothing scrolls sideways',
    ).toBe(0);

    await page.setViewportSize({ width: 1440, height: 900 });
    await page.getByRole('button', { name: 'Add speaker' }).click();
    await expect(page.getByText(/^\d+\. Item \d+$/), "a new item's number shows once").toHaveCount(0);
});

test("a record's title takes the room up to its actions before it wraps, beside an open discussion too", async ({
    page,
}) => {
    await page.setViewportSize({ width: 1440, height: 1000 });
    await page.goto('/admin/forge/posts/6');
    const title = page.getByRole('heading', { level: 1, name: 'WebAssembly components in practice' });
    const lines = () =>
        title.evaluate((heading) => heading.clientHeight / parseFloat(getComputedStyle(heading).lineHeight));
    await page.getByRole('button', { name: /^Discussion/ }).click();
    await expect(page.getByRole('region', { name: 'Discussion' })).toBeVisible();
    await expect.poll(lines, 'the title keeps to one line').toBeLessThan(1.5);
    const more = page.getByRole('group', { name: 'Page actions' }).getByRole('button', { name: 'More' });
    expect((await box(more)).x, 'which ends before the actions').toBeGreaterThanOrEqual(
        (await box(title)).x + (await box(title)).width,
    );
});

test.describe('with a thumb', () => {
    test.use({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });

    test('the row of a checkbox or a radio without a description is 44 px high and takes the tap', async ({ page }) => {
        await page.goto('/admin/forge/posts/58/edit');
        for (const control of [
            page.getByRole('radio', { name: 'Public', exact: true }),
            page.getByRole('checkbox', { name: 'Comments', exact: true }),
        ]) {
            const checked = await control.isChecked();
            const row = control.locator('xpath=ancestor::*[@data-slot="field"][1]');
            await row.scrollIntoViewIfNeeded();
            const { width, height } = await box(row);
            expect(height, 'tall enough for a thumb').toBeGreaterThanOrEqual(44);
            await row.tap({ position: { x: width - 4, y: height - 4 } });
            await expect(control, 'the corner of the row takes the tap').toBeChecked({ checked: !checked });
        }

        await page.goto('/admin/forge/meetups/create');
        const [students, teams] = ['Students', 'Teams'].map((name) =>
            page.getByRole('checkbox', { name, exact: true }).locator('xpath=ancestor::*[@data-slot="field"][1]'),
        );
        await students.scrollIntoViewIfNeeded();
        expect((await box(students)).height).toBeGreaterThanOrEqual(44);
        expect((await box(teams)).y, "a list's rows don't overlap").toBeGreaterThanOrEqual(
            (await box(students)).y + (await box(students)).height,
        );
    });

    test("the merge tags of an issue's subject open clear of its box", async ({ page }) => {
        await page.goto('/admin/forge/issues/6/edit');
        const subject = page
            .locator('[data-slot="input-group"]')
            .filter({ has: page.getByRole('textbox', { name: 'Subject' }) });
        await subject.getByRole('button', { name: 'Insert a merge tag' }).tap();
        const menu = page.getByRole('menu');
        await expect(async () => {
            const [field, tags] = [await box(subject), await box(menu)];
            expect(tags.y, 'under the box').toBeGreaterThanOrEqual(field.y + field.height);
            expect(Math.abs(tags.x + tags.width - field.x - field.width), 'up to its end').toBeLessThanOrEqual(1);
        }).toPass({ timeout: 5000 });
    });
});
