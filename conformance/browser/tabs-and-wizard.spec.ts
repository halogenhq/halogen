// Tabs and the Wizard: the Staff form's vertical tabs, which keep the open tab in the URL and open the tab whose
// field fails to save, and the Issue wizard, whose "Next" asks the server to validate the step over Precognition, writes
// nothing, and opens the next step only once it passes. The seed's issues are numbered from 1. It creates a draft
// issue whose number and subject are unique to the run.
import type { Page, Request } from '@playwright/test';

import { expect, staff, test } from './support';

test.use({ storageState: staff('admin') });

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

    // Tabs: the open tab follows the URL, and a field that fails to save marks its tab.
    await page.goto('/admin/forge/staff/create');
    await expect(
        page.getByRole('tablist').filter({ has: tab(page, 'Profile') }),
        "a person's settings read down a vertical list of tabs",
    ).toHaveAttribute('aria-orientation', 'vertical');
    await expect(tab(page, 'Profile'), 'the first tab opens').toHaveAttribute('aria-selected', 'true');
    await tab(page, 'Profile').focus();
    await page.keyboard.press('ArrowDown');
    await expect(tab(page, 'Beats'), 'ArrowDown moves down the vertical list').toBeFocused();
    await page.keyboard.press('ArrowUp');
    await expect(tab(page, 'Profile'), 'and ArrowUp back up it').toBeFocused();
    await tab(page, 'Beats').click();
    await page.waitForURL('/admin/forge/staff/create?tab=beats');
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
    await expect(page.getByLabel('Name', { exact: true }), 'which opens on the first of them').toBeFocused();
    await page.getByLabel('Name', { exact: true }).fill(`Tab Tester ${run}`);
    // Taken by the seeded admin, which only the server knows.
    await page.getByLabel('Email', { exact: true }).fill('test@example.com');
    await tab(page, 'Beats').click();
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await expect(tab(page, /Profile.*1 error/), 'a field that fails to save marks its tab').toBeVisible();
    await expect(page.getByLabel('Email', { exact: true }), 'which opens on it').toBeFocused();
    await tab(page, 'Beats').click();
    await page.getByRole('button', { name: '1 error', exact: true }).click();
    await expect(page.getByLabel('Email', { exact: true }), "and the form's status leads back to it").toBeFocused();
    await tab(page, 'Beats').click();
    await expect(tab(page, 'Beats'), 'a tab without errors has no badge').not.toContainText('error');

    // The wizard: a step with invalid input sends one Precognition request, writes nothing, and stays.
    const precognition: Request[] = [];
    page.on('request', (request) => request.headers()['precognition'] === 'true' && precognition.push(request));
    await page.goto('/admin/forge/issues/create');
    await expect(page.getByRole('button', { name: 'Create', exact: true }), 'only the last step submits').toBeHidden();
    const rejected = await validate(page);
    expect(rejected.status(), 'the server rejects the step').toBe(422);
    expect(rejected.headers()['precognition'], 'the answer is a Precognition answer').toBe('true');
    await page.getByText('The subject field is required.').waitFor();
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
    await page.getByText('Sent on Hanoi time').waitFor();
    await page.getByRole('group', { name: 'Track opens' }).getByRole('button', { name: 'Yes' }).click();
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    // The last step saves the issue.
    await page.waitForURL(/\/admin\/forge\/issues\/\d+\/edit/);
    expect(precognition, 'the save itself is no Precognition request').toHaveLength(4);
});

test.describe('on a phone', () => {
    test.use({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });

    test("the wizard's buttons stay at the end of the screen, the main one first", async ({ page, errors, run }) => {
        errors.allow(/status of 422/);
        await page.goto('/admin/forge/issues/create');
        const next = page.getByRole('button', { name: 'Next' });
        await expect(next, 'Next shows before the page scrolls').toBeInViewport({ ratio: 1 });

        await page
            .getByLabel('Number', { exact: true })
            .fill(String(2_000_000 + (Number.parseInt(run, 36) % 1_000_000)));
        const subject = page.getByLabel('Subject', { exact: true });
        await subject.fill(`The Forge Weekly ${run}`);
        await subject.press('Enter');
        await page.waitForURL(/[?&]step=sections/);

        await expect(next).toBeInViewport({ ratio: 1 });
        await next.focus();
        await page.keyboard.press('Tab');
        await expect(page.getByRole('button', { name: 'Back', exact: true }), 'Tab reaches Back').toBeFocused();
    });
});
