// A screen that the assistant composes, kept for the team. Linh Tran, the admin, asks how publishing went this quarter,
// whose answer draws figures, a chart by section and a table at the conversation's width; she saves it, shares it with
// the newsroom and pins it. Bao Le, a contributor who reads the panel in Vietnamese, opens it from his sidebar and sees
// his own posts alone, since each part resolves for its viewer, then keeps a copy of his own, which he renames while
// the shared one stays hers. On a phone its parts stack. The screen's title is the script's, so a rerun on the same
// seed finds a screen of each run.
import type { Locator } from '@playwright/test';

import { words } from './forge';
import {
    ask,
    audit,
    cellsOf,
    closing,
    expect,
    navigation,
    openAssistant,
    records,
    signIn,
    test,
    toast,
} from './support';

const en = words('en');
const vi = words('vi');
const PHONE = { width: 390, height: 800 };
const QUESTION = 'How did publishing go this quarter?';
const TITLE = 'Publishing this quarter';

// The first cell with text, past a list's selection checkbox, which a screen's table has none of.
const titlesOf = (table: Locator) => cellsOf(records(table)).filter({ hasText: /\S/ }).first().allInnerTexts();

// How many lines an element's text takes.
const linesOf = (element: Locator) =>
    element.evaluate((node) => {
        const range = document.createRange();
        range.selectNodeContents(node);
        return new Set([...range.getClientRects()].map((rect) => Math.round(rect.bottom))).size;
    });

test.describe.serial('a screen for the team', () => {
    test('the admin saves the answer as a screen, shares it and pins it', async ({ page }) => {
        await signIn(page, 'admin');
        await page.goto('/admin/forge');
        const panel = await openAssistant(page, en);
        const answer = await ask(panel, en, QUESTION);
        await expect(answer).toContainText(closing(QUESTION, 'en'));
        const screen = answer.getByRole('region', { name: TITLE, exact: true });
        await expect(screen.getByText('Published', { exact: true })).toBeVisible();
        await expect(screen.getByRole('region', { name: 'Every published post, by section', exact: true })).toBeVisible();
        await expect(screen.getByRole('list', { name: 'The latest', exact: true }).getByRole('listitem').first()).toBeVisible();

        // Saving opens the saved screen. The seed's screen of the same title is the admin's too, so the list's link is
        // found by its address.
        await screen.getByRole('button', { name: en['screens.save'], exact: true }).click();
        await toast(page, en['screens.saved']).waitFor();
        await page.waitForURL(/\/admin\/forge\/screens\/[^/]+$/);
        const saved = new URL(page.url()).pathname;
        await page.goto('/admin/forge/screens');
        await page
            .getByRole('link', { name: TITLE, exact: true })
            .and(page.locator(`[href$="${saved}"]`))
            .click();
        await expect(page.getByRole('heading', { level: 1, name: TITLE, exact: true })).toBeVisible();
        await expect(page.getByRole('region', { name: 'The latest', exact: true })).toBeVisible();

        // Its menu's checkboxes keep the menu open, so the share and the pin go in one opening.
        const pinned = navigation(page).getByRole('link', { name: TITLE, exact: true });
        const before = await pinned.count();
        await page.getByRole('button', { name: en['actions.more'], exact: true }).click();
        const share = page.getByRole('menuitemcheckbox', { name: en['screens.share'], exact: true });
        await share.click();
        await expect(share).toBeChecked();
        const pin = page.getByRole('menuitemcheckbox', { name: en['screens.pin'], exact: true });
        await pin.click();
        await expect(pin).toBeChecked();
        await page.keyboard.press('Escape');
        await expect(pinned, 'the sidebar lists the pinned screen').toHaveCount(before + 1);
        await audit(page, "a screen's page");
    });

    test('a contributor opens the shared screen from his sidebar and sees his own posts alone', async ({ page }) => {
        await signIn(page, 'contributor');
        await page.goto('/admin/forge');
        await navigation(page, vi['layout.navigation']).getByRole('link', { name: TITLE, exact: true }).first().click();
        await expect(page.getByRole('heading', { level: 1, name: TITLE, exact: true })).toBeVisible();
        const latest = page.getByRole('region', { name: 'The latest', exact: true }).getByRole('table');
        await expect(records(latest).first()).toBeVisible();
        const shown = await titlesOf(latest);
        await expect(
            page.getByRole('button', { name: vi['actions.more'], exact: true }),
            'only its owner changes it',
        ).toHaveCount(0);

        // His posts list holds his own posts alone, in the same order the table sorts them.
        await page.goto('/admin/forge/posts?filter[published]=1&sort=-published_at');
        const posts = page.getByRole('table', { name: 'Bài viết', exact: true });
        await records(posts).first().waitFor();
        const own = await titlesOf(posts);
        expect(shown.length).toBeGreaterThan(0);
        expect(own.slice(0, shown.length), 'the screen counts what he may read').toEqual(shown);
    });

    test('a contributor keeps a copy of the shared screen, his own to rename', async ({ page, run }) => {
        await signIn(page, 'contributor');
        await page.goto('/admin/forge');
        await navigation(page, vi['layout.navigation']).getByRole('link', { name: TITLE, exact: true }).first().click();
        const shared = page.url();
        await page.getByRole('button', { name: vi['screens.copy'], exact: true }).click();
        await page.waitForURL((url) => url.href !== shared && /\/admin\/forge\/screens\/[^/]+$/.test(url.pathname));
        await expect(page.getByRole('heading', { level: 1, name: TITLE, exact: true })).toBeVisible();

        const mine = `My quarter ${run}`;
        await page.getByRole('button', { name: vi['actions.more'], exact: true }).click();
        await page.getByRole('menuitem', { name: vi['screens.rename'], exact: true }).click();
        const dialog = page.getByRole('dialog', { name: vi['screens.rename'], exact: true });
        await dialog.getByLabel(vi['screens.title_label'], { exact: true }).fill(mine);
        await dialog.getByRole('button', { name: vi['screens.rename'], exact: true }).click();
        await expect(page.getByRole('heading', { level: 1, name: mine, exact: true })).toBeVisible();

        await page.goto('/admin/forge/screens');
        await expect(page.getByRole('link', { name: mine, exact: true }), 'the copy is his').toBeVisible();
        const others = page.getByRole('region', { name: vi['screens.shared_with_you'], exact: true });
        await expect(
            others.getByRole('link', { name: TITLE, exact: true }),
            "the shared one stays the admin's",
        ).not.toHaveCount(0);
    });

    test("a screen's parts stack on a phone", async ({ browser }) => {
        const phone = await browser.newContext({ viewport: PHONE, hasTouch: true, isMobile: true });
        const page = await phone.newPage();
        await signIn(page, 'admin');
        await page.goto('/admin/forge/screens');
        const link = page.getByRole('link', { name: TITLE, exact: true }).first();
        expect(await linesOf(link.getByText(TITLE, { exact: true })), 'the pins, the share and the time wrap under the title').toBe(1);
        await link.click();
        const chart = page.getByRole('region', { name: 'Every published post, by section', exact: true });
        const latest = page.getByRole('region', { name: 'The latest', exact: true });
        await expect(chart).toBeVisible();
        await expect(
            latest.getByRole('list', { name: 'The latest', exact: true }).getByRole('listitem').first(),
        ).toBeVisible();
        // The two boxes are read one after the other, and the parts above them may still load between the two.
        await expect(async () => {
            const [top, bottom] = [await chart.boundingBox(), await latest.boundingBox()];
            expect(bottom!.y, 'the table comes under the half-width chart').toBeGreaterThanOrEqual(
                top!.y + top!.height,
            );
            expect(top!.width, 'the chart takes the whole width').toBeGreaterThan(PHONE.width * 0.8);
        }).toPass({ timeout: 5000 });
        await page.getByRole('button', { name: en['actions.more'], exact: true }).click();
        for (const item of await page.getByRole('menu').getByRole('menuitemcheckbox').all()) {
            expect(await linesOf(item), 'the menu is as wide as its items').toBe(1);
        }
        await page.keyboard.press('Escape');
        await audit(page, "a screen's page on a phone");
    });
});
