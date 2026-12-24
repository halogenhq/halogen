// The account pages in every state, the ones that The Forge never shows among them (`account-pages.ts`), at 390 px with
// touch and at 1440 px: what the card holds stands apart by the card's one gap, a text stays inside its button and the
// card, and axe finds no violation. The contributors' sign-up is measured as the portal serves it too.
import type { Page } from '@playwright/test';

import { ACCOUNT_PAGES, openAccountPage } from './account-pages';
import { audit, expect, test } from './support';

const VIEWS = [
    { width: 390, height: 844, touch: true },
    { width: 1440, height: 900, touch: false },
];

/** The gap between what the card holds, in pixels. */
const GAP = 20;

/** What is misplaced on the page, each named with what it is beside or how far it reaches. */
const misplaced = (page: Page) =>
    page.evaluate((gap) => {
        const card = document.querySelector('[data-halogen-auth-card]');
        const root = card ?? document.querySelector('main')!;
        const found: string[] = [];
        const box = (element: Element) => element.getBoundingClientRect();
        const name = (element: Element) => `"${element.textContent.trim().slice(0, 30)}"`;
        const shown = (parent: Element) =>
            [...parent.children].filter(
                (child) =>
                    box(child).width > 1 &&
                    box(child).height > 1 &&
                    child.checkVisibility({ visibilityProperty: true }),
            );
        const parents = [root, ...root.querySelectorAll('[data-slot="card-content"], [data-slot="field-group"]')];
        for (const parent of parents) {
            const inCard = parent.matches('[data-slot="card-content"]');
            const children = shown(parent);
            for (const [index, after] of children.entries()) {
                const before = children[index - 1];
                if (!before) continue;
                const distance = Math.round(box(after).top - box(before).bottom);
                if (inCard ? distance !== gap : distance <= 0) {
                    found.push(`${name(after)} is ${distance} px under ${name(before)}`);
                }
            }
        }
        for (const control of root.querySelectorAll('button, a')) {
            const range = document.createRange();
            range.selectNodeContents(control);
            const text = range.getBoundingClientRect();
            if (text.width > 1 && (text.left < box(control).left - 1 || text.right > box(control).right + 1)) {
                found.push(`${name(control)} runs out of its control`);
            }
        }
        for (const text of root.querySelectorAll('p, h1, span')) {
            const lines = box(text).height / parseFloat(getComputedStyle(text).lineHeight);
            if (box(text).width < 100 && lines > 3)
                found.push(`${name(text)} is squeezed into ${Math.round(lines)} lines`);
        }
        const beyond = document.documentElement.scrollWidth - innerWidth;
        if (beyond > 0) found.push(`the page scrolls ${beyond} px sideways`);
        return found;
    }, GAP);

for (const { width, height, touch } of VIEWS) {
    test.describe(`at ${width} px`, () => {
        test.use({ viewport: { width, height }, hasTouch: touch });

        for (const name of Object.keys(ACCOUNT_PAGES)) {
            test(`nothing touches on ${name}`, async ({ page }) => {
                await openAccountPage(page, name);
                expect(await misplaced(page)).toEqual([]);
                await audit(page, name);
            });
        }

        test('nothing touches on the sign-up with its errors', async ({ page }) => {
            await openAccountPage(page, 'register');
            await page.getByRole('button', { name: 'Create account' }).click();
            await expect(page.getByText('The name field is required.')).toBeVisible();
            expect(await misplaced(page)).toEqual([]);
        });

        test('a long brand name leaves the environment its room', async ({ page }) => {
            await openAccountPage(page, 'login', {
                brandLogo: undefined,
                brandName: 'The Quarterly Review of Books',
            });
            const badge = page.locator('[data-halogen-environment="badge"] [data-halogen-badge] > span');
            expect(await badge.evaluate((element) => element.scrollWidth - element.clientWidth)).toBe(0);
        });

        test("nothing touches on the contributors' sign-up", async ({ page }) => {
            await page.goto('/write/register');
            await page.getByRole('heading', { level: 1 }).waitFor();
            expect(await misplaced(page)).toEqual([]);
        });
    });
}
