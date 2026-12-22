// How The Forge's forms lay out and where they put the focus: the Issue wizard's Next, which takes the focus to the
// step's first invalid field; the settings' inline labels, whose hint actions and toggle keep to their own fields; a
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

    const answered = page.waitForResponse((response) => response.request().headers()['precognition'] === 'true');
    await page.getByRole('button', { name: 'Next' }).click();
    expect((await answered).status()).toBe(422);
    await page.getByText('The number field is required.').waitFor();
    await expect(
        page.getByLabel('Number', { exact: true }),
        "the step's first invalid field takes the focus, as a failed save's does (UX-010)",
    ).toBeFocused();
});

test("the settings' inline labels keep hint actions and the toggle with their own fields", async ({ page }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto('/admin/forge/website/settings');

    const email = page.getByLabel('Contact email', { exact: true });
    const send = page.getByRole('button', { name: 'Send a test email' });
    const label = page.getByText('Contact email', { exact: true });
    const [emailBox, sendBox, labelBox] = await Promise.all([box(email), box(send), box(label)]);
    expect(sendBox.x, 'the hint action sits under the control, not in the label column').toBeGreaterThanOrEqual(
        emailBox.x,
    );
    expect(sendBox.y, 'and below it, not on it').toBeGreaterThanOrEqual(emailBox.y + emailBox.height - 1);
    expect(labelBox.y, "and the control stays on its label's line").toBeGreaterThanOrEqual(emailBox.y);
    expect(labelBox.y + labelBox.height).toBeLessThanOrEqual(emailBox.y + emailBox.height);
    expect(labelBox.x + labelBox.width, 'the label stays in its column').toBeLessThanOrEqual(emailBox.x);

    const toggle = page.getByRole('switch', { name: 'Open new posts for comments' });
    const toggleLabel = page.getByText('Open new posts for comments', { exact: true });
    expect(
        Math.abs((await middle(toggle)) - (await middle(toggleLabel))),
        "a toggle keeps its switch on its own label's line (UX-005)",
    ).toBeLessThan(8);
    expect((await box(toggle)).x, 'in the control column').toBeGreaterThanOrEqual(emailBox.x - 1);
});

test("a staff member's flat Security sections keep their header and footer apart from their fields", async ({
    page,
}) => {
    await page.goto('/admin/forge/staff/2/edit?tab=security');
    const password = page.getByRole('group', { name: 'Password' });
    const description = password.getByText('Leave it blank to keep the current one.');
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

    const minutes = agenda.getByRole('textbox', { name: /Minutes/ }).or(agenda.getByRole('spinbutton')).first();
    const remove = agenda.getByRole('button', { name: /Delete/ }).first();
    expect(
        Math.abs((await middle(remove)) - (await middle(minutes))),
        "a row's actions sit on its last input's line (UX-072)",
    ).toBeLessThan(3);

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
    const save = page.getByRole('button', { name: 'Save changes', exact: true });
    expect((await box(save)).y, 'the profile saves before its AI access begins').toBeLessThan((await box(access)).y);
});
