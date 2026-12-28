// How The Forge's forms lay out and where they put the focus: the Issue wizard's Next, which takes the focus to the
// step's first invalid field; the settings' hint action and toggle, each on the line of its label; a
// staff member's flat Security sections, spaced like carded ones; a meetup's Agenda, a table repeater that stacks on a
// phone with its row controls on the inputs' line, and its Speakers, whose new item isn't numbered twice; and the
// profile, whose AI access is one card after the profile's own Save. It writes nothing.
import type { Locator } from '@playwright/test';

import { expect, staff, test } from './support';

test.use({ storageState: staff('admin') });

const box = async (locator: Locator) => (await locator.boundingBox())!;

const middle = async (locator: Locator) => {
    const { y, height } = await box(locator);
    return y + height / 2;
};

test("a failed Next in the issue wizard focuses the step's first invalid field", async ({ page, errors }) => {
    errors.allow(/status of 422/);
    await page.goto('/admin/forge/issues/create');
    await page.getByLabel('Number', { exact: true }).fill('');

    const answered = page.waitForResponse((response) => response.request().headers()['precognition'] === 'true');
    await page.getByRole('button', { name: 'Next' }).click();
    expect((await answered).status()).toBe(422);
    await page.getByText('The number field is required.').waitFor();
    await expect(
        page.getByLabel('Number', { exact: true }),
        "the step's first invalid field takes the focus, as a failed save's does (UX-010)",
    ).toBeFocused();
});

test("the settings' hint action sits on its field's label line, and a toggle's switch at the end of its row", async ({
    page,
}) => {
    for (const width of [1440, 390]) {
        await page.setViewportSize({ width, height: 900 });
        await page.goto('/admin/forge/website/settings');
        const email = await box(page.getByLabel('Contact email', { exact: true }));
        const label = page.getByText('Contact email', { exact: true });
        const send = page.getByRole('button', { name: 'Send a test email' });
        expect(Math.abs((await middle(send)) - (await middle(label))), 'one line').toBeLessThan(4);
        expect((await box(send)).y + (await box(send)).height, 'over the control').toBeLessThanOrEqual(email.y + 1);

        const toggle = page.getByRole('switch', { name: 'Open new posts for comments' });
        const text = page.getByText('Open new posts for comments', { exact: true });
        expect(Math.abs((await middle(toggle)) - (await middle(text))), "the label's line (UX-005)").toBeLessThan(8);
        const end = (await box(toggle)).x + (await box(toggle)).width;
        expect(Math.abs(end - (email.x + email.width)), "ends where the card's fields do").toBeLessThan(2);
        expect((await box(text)).x, 'the label starts where they do').toBeCloseTo(email.x, 0);
    }
});

test("a staff member's flat Security sections keep their header and footer apart from their fields", async ({
    page,
}) => {
    await page.goto('/admin/forge/staff/2/edit?tab=security');
    const password = page.getByRole('group', { name: 'Password' });
    const description = password.getByText('Leave it blank to keep the current one');
    const field = password.getByLabel('Password', { exact: true });
    const gap = (await box(field)).y - ((await box(description)).y + (await box(description)).height);
    expect(gap, "the description doesn't touch the first field (UX-025)").toBeGreaterThanOrEqual(12);
    const confirm = password.getByLabel('Confirm password', { exact: true });
    const save = password.getByRole('button').last();
    const footer = (await box(save)).y - ((await box(confirm)).y + (await box(confirm)).height);
    expect(footer, "and its action doesn't touch the last control").toBeGreaterThanOrEqual(12);
});

test("a meetup's Agenda stacks on a phone with every field in reach, and a new speaker isn't numbered twice", async ({
    page,
}) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto('/admin/forge/meetups/6/edit');

    const agenda = page.getByRole('group', { name: 'Agenda' }).first().locator('table');
    await agenda.scrollIntoViewIfNeeded();
    const title = agenda.getByRole('textbox', { name: /Title/ }).first();
    expect((await box(title)).width, 'the unsized Title keeps a usable width (UX-013)').toBeGreaterThan(200);
    expect(
        await agenda.evaluate((table) => table.parentElement!.scrollWidth - table.parentElement!.clientWidth),
        'and nothing scrolls sideways',
    ).toBe(0);

    const remove = agenda.getByRole('button', { name: /Delete/ }).first();
    expect(await middle(remove), "a row's actions head its fields").toBeLessThan((await box(title)).y);

    await page.setViewportSize({ width: 1440, height: 900 });
    await page.getByRole('button', { name: 'Add speaker' }).click();
    await expect(page.getByText(/^\d+\. Item \d+$/), "a new item's number shows once (UX-067)").toHaveCount(0);
});

test("the profile's AI access is one card, after the profile's fields and their Save", async ({ page }) => {
    await page.goto('/admin/forge/profile');
    const access = page.getByRole('region', { name: 'AI access' });
    await expect(access).toBeVisible();
    expect(
        await access.evaluate((element) => element.parentElement?.closest('[data-slot="card"]') === null),
        'no card wraps its own card (UX-022)',
    ).toBe(true);
    const profile = page.locator('form').filter({ has: page.getByRole('group', { name: 'Account' }) });
    const save = profile.getByRole('button', { name: 'Save changes', exact: true });
    expect((await box(save)).y, 'the profile saves before its AI access begins').toBeLessThan((await box(access)).y);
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
    await expect.poll(lines, 'the title keeps to one line').toBeCloseTo(1, 1);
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
});
