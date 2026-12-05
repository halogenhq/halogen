// Focus and announcements (WCAG 2.2 SC 2.4.3 and 4.1.3): the Publish and Change author modals, a post's Delete
// confirmation and the Settings page's Invite staff slide-over hold the focus, so that Tab and Shift+Tab from their
// last and first controls stay inside, and leave the page behind them hidden and inert; a search of the posts
// announces its result summary once; and a tab of the Staff form that a failed save marks is named with its error
// count apart from its label. It changes nothing: every modal closes without running, and the Staff form's save fails.
import type { Locator, Page } from '@playwright/test';

import { expect, logIn, test } from './support';

/** Whether the focus is inside `container`. */
const holds = (container: Locator) => container.evaluate((element) => element.contains(document.activeElement));

/**
 * Tabs forward past the modal's last control and backward past its first, a full round and more each way, and expects
 * the focus to come back inside it each time, while the page behind it is hidden from assistive technology and takes
 * no pointer. UI SDK's modal makes that page inert, and moves the focus from its last control to its first, or from its
 * first to its last, on the key press itself; each step polls, so it holds however the focus moves.
 */
async function expectContained(page: Page, modal: Locator, name: string) {
    await expect(modal).toBeVisible();
    const heading = page.locator('h1');
    expect(
        await heading.evaluate((element) => !!element.closest('[aria-hidden="true"], [inert]')),
        `the page behind the ${name} is hidden`,
    ).toBe(true);
    expect(
        await heading.evaluate((element) => {
            const box = element.getBoundingClientRect();
            return element.contains(document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2));
        }),
        `the page behind the ${name} takes no pointer`,
    ).toBe(false);
    const stops = await modal.evaluate(
        (element) =>
            [...element.querySelectorAll<HTMLElement>('button, input, select, textarea, a[href], [tabindex]')].filter(
                (control) => control.tabIndex >= 0 && !control.matches(':disabled') && control.checkVisibility(),
            ).length,
    );
    expect(stops, `the ${name} has controls`).toBeGreaterThan(0);
    for (const key of ['Tab', 'Shift+Tab']) {
        for (let step = 0; step <= stops + 1; step++) {
            await page.keyboard.press(key);
            await expect.poll(() => holds(modal), `${key} stays inside the ${name}, step ${step + 1}`).toBe(true);
        }
    }
}

test('modals hold the focus and the page behind them is inert', async ({ page }) => {
    await logIn(page);

    // A draft offers Publish in its row, a dialog with a field, which Escape closes back to its trigger.
    await page.goto('/admin/posts?search=in%20practice');
    const draft = page
        .locator('tbody tr[data-record-row]')
        .filter({ has: page.getByRole('button', { name: 'Publish', exact: true }) })
        .first();
    const publish = draft.getByRole('button', { name: 'Publish', exact: true });
    await publish.click();
    const confirmation = page.getByRole('dialog', { name: 'Publish' });
    await expectContained(page, confirmation, 'Publish modal');
    await page.keyboard.press('Escape');
    await confirmation.waitFor({ state: 'detached' });
    await expect(publish, 'the focus returns to Publish').toBeFocused();

    // Change author, a dialog with a relationship select, opened from the row's menu.
    const menu = draft.getByRole('button', { name: 'Open actions' });
    await menu.click();
    await page.getByRole('menuitem', { name: 'Change author' }).click();
    const handOver = page.getByRole('dialog', { name: 'Hand the post over' });
    await expectContained(page, handOver, 'Change author modal');
    await handOver.getByRole('button', { name: 'Cancel' }).click();
    await handOver.waitFor({ state: 'detached' });
    await expect(menu, "the focus returns to the row's menu").toBeFocused();

    // Delete, an alert dialog.
    await menu.click();
    await page.getByRole('menuitem', { name: 'Delete' }).click();
    const deletion = page.getByRole('alertdialog');
    await expectContained(page, deletion, 'Delete confirmation');
    await deletion.getByRole('button', { name: 'Cancel' }).click();
    await deletion.waitFor({ state: 'detached' });

    // Invite staff, a slide-over.
    await page.goto('/admin/settings');
    await page.getByRole('button', { name: 'Invite staff' }).click();
    const invite = page.getByRole('dialog', { name: 'Invite staff' });
    await expectContained(page, invite, 'Invite staff slide-over');
    await page.keyboard.press('Escape');
    await invite.waitFor({ state: 'detached' });
});

test("a search announces the list's result summary once", async ({ page }) => {
    await logIn(page);
    await page.goto('/admin/posts');
    await page.locator('tbody tr').first().waitFor();
    // UI SDK's polite live region, which `announce` writes to.
    const region = page.locator('[data-ui-sdk-announcer][aria-live=polite]');
    await region.evaluate((element) => {
        const announced: string[] = [];
        (window as unknown as { announced: string[] }).announced = announced;
        new MutationObserver(() => {
            const text = element.textContent?.trim();
            if (text) announced.push(text);
        }).observe(element, { childList: true, characterData: true, subtree: true });
    });

    // Typed a key at a time, as a person types, which the list searches once the typing pauses.
    await page.getByRole('textbox', { name: 'Search', exact: true }).pressSequentially('in practice', { delay: 40 });
    await page.waitForURL(/search=in/);
    const summary = page.getByRole('main').getByText(/^Showing 1 to \d+ of 12 results$/);
    await expect(summary, 'the search finds the twelve posts in practice').toBeVisible();
    await expect(region, 'the live region reads the summary').toHaveText((await summary.textContent())!);
    // Longer than the announcement's debounce, so that a second one would have come.
    await page.waitForTimeout(1500);
    const announced = await page.evaluate(() => (window as unknown as { announced: string[] }).announced);
    expect(announced, 'the summary is announced once').toEqual([await summary.textContent()]);

    // A page change announces the next page's range.
    await page.getByRole('button', { name: 'Next' }).click();
    await expect(region, 'a page change announces its range').toHaveText(/^Showing 11 to 12 of 12 results$/);
});

test("a tab's name tells its errors apart from its label", async ({ page, errors, run }) => {
    // The rejected save answers 422.
    errors.allow(/status of 422/);
    await logIn(page);
    await page.goto('/admin/staff/create');
    await page.getByLabel('Name', { exact: true }).fill(`Named Tab ${run}`);
    // Taken by the seeded admin, which only the server knows.
    await page.getByLabel('Email', { exact: true }).fill('test@example.com');
    await page.getByRole('tab', { name: 'Security' }).click();
    await page.getByRole('textbox', { name: 'Password', exact: true }).fill('a-password');
    await page.getByLabel('Confirm password', { exact: true }).fill('a-password');
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await expect(
        page.getByRole('tab', { name: 'Profile, 1 error', exact: true }),
        "the tab's name separates its error count",
    ).toBeVisible();
    await expect(
        page.getByRole('tab', { name: 'Security', exact: true }),
        'a tab without errors keeps its label',
    ).toBeVisible();
});
