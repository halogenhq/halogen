// Tabs and the Wizard: the Staff form's vertical tabs, which keep the open tab in the URL and mark a tab whose field
// fails to save, and the Issue wizard, whose "Next" asks the server to validate the step over Precognition, writes
// nothing, and opens the next step only once it passes. The seed's issues are numbered from 1. It creates a draft
// issue whose number and subject are unique to the run.
import type { Page, Request } from '@playwright/test';

import { expect, logIn, test } from './support';

const tab = (page: Page, name: string | RegExp) => page.getByRole('tab', { name });

/** Clicks Next and returns the Precognition response that validates the step. */
async function validate(page: Page) {
    const answered = page.waitForResponse((response) => response.request().headers()['precognition'] === 'true');
    await page.getByRole('button', { name: 'Next' }).click();
    return answered;
}

test("the staff form's tabs and the issue wizard", async ({ page, errors, run }) => {
    // The rejected steps and the email that checks itself as the user goes answer 422.
    errors.allow(/status of 422/);
    await logIn(page);

    // Tabs: the open tab follows the URL, and a field that fails to save marks its tab.
    await page.goto('/admin/staff/create');
    await expect(
        page.getByRole('tablist').filter({ has: tab(page, 'Profile') }),
        "a person's settings read down a vertical list of tabs",
    ).toHaveAttribute('aria-orientation', 'vertical');
    await expect(tab(page, 'Profile'), 'the first tab opens').toHaveAttribute('aria-selected', 'true');
    await tab(page, 'Profile').focus();
    await page.keyboard.press('ArrowDown');
    await expect(tab(page, 'Security'), 'ArrowDown moves down the vertical list').toBeFocused();
    await page.keyboard.press('ArrowUp');
    await expect(tab(page, 'Profile'), 'and ArrowUp back up it').toBeFocused();
    await tab(page, 'Beats').click();
    await page.waitForURL('/admin/staff/create?tab=beats');
    await expect(
        page.getByRole('checkbox', { name: 'News', exact: true }),
        'a tab shows its fields and the URL names it',
    ).toBeVisible();
    await page.reload();
    await expect(tab(page, 'Beats'), 'a reload opens the tab that the URL names').toHaveAttribute(
        'aria-selected',
        'true',
    );

    // The form leaves its validation to the server, whose errors mark the tab that holds the fields.
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await expect(tab(page, /Profile.*error/), "a blank form's errors mark the tab of its fields").toBeVisible();
    await tab(page, 'Profile').click();
    await page.getByLabel('Name', { exact: true }).fill(`Tab Tester ${run}`);
    // Taken by the seeded admin, which only the server knows.
    await page.getByLabel('Email', { exact: true }).fill('test@example.com');
    await tab(page, 'Security').click();
    await page.getByRole('textbox', { name: 'Password', exact: true }).fill('a-password');
    await page.getByLabel('Confirm password', { exact: true }).fill('a-password');
    await tab(page, 'Beats').click();
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await expect(tab(page, /Profile.*1 error/), 'a field that fails to save marks its inactive tab').toBeVisible();
    await expect(tab(page, 'Beats'), 'the open tab stays open after the failed save').toHaveAttribute(
        'aria-selected',
        'true',
    );
    await expect(tab(page, 'Beats'), 'a tab without errors has no badge').not.toContainText('error');

    // The wizard: a step with invalid input sends one Precognition request, writes nothing, and stays.
    const precognition: Request[] = [];
    page.on('request', (request) => request.headers()['precognition'] === 'true' && precognition.push(request));
    await page.goto('/admin/issues/create');
    await expect(page.getByRole('button', { name: 'Create', exact: true }), 'only the last step submits').toBeHidden();
    const rejected = await validate(page);
    expect(rejected.status(), 'the server rejects the step').toBe(422);
    expect(rejected.headers()['precognition'], 'the answer is a Precognition answer').toBe('true');
    await page.getByText('The number field is required.').waitFor();
    expect(precognition, 'the step makes one Precognition request').toHaveLength(1);
    const only = precognition[0].headers()['precognition-validate-only'].split(',');
    expect(only, "it validates the step's fields").toEqual(expect.arrayContaining(['number', 'subject']));
    expect(only, "and only the step's").not.toContain('sections');
    expect(new URL(page.url()).searchParams.get('step'), "the step doesn't advance").toBeNull();

    // A number that a seeded issue already has fails on the server alone.
    await page.getByLabel('Number', { exact: true }).fill('1');
    await page.getByLabel('Subject', { exact: true }).fill(`The Forge Weekly ${run}`);
    expect((await validate(page)).status(), 'the server rejects a number already taken').toBe(422);
    await page.getByText('The number has already been taken.').waitFor();

    await page.getByLabel('Number', { exact: true }).fill(String(1000 + (Number.parseInt(run, 36) % 1_000_000)));
    expect((await validate(page)).status(), 'the server accepts the valid step').toBe(204);
    await page.getByRole('button', { name: 'Add a section' }).waitFor();
    // The next step opens, and the URL names it.
    await page.waitForURL(/[?&]step=sections/);

    expect((await validate(page)).status(), 'an issue may go on without sections yet').toBe(204);
    await page.getByText('Issues go out on Hanoi time').waitFor();
    await page.getByRole('group', { name: 'Track opens' }).getByRole('button', { name: 'Yes' }).click();
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    // The last step saves the issue.
    await page.waitForURL(/\/admin\/issues\/\d+\/edit/);
    expect(precognition, 'the save itself is no Precognition request').toHaveLength(4);
});
