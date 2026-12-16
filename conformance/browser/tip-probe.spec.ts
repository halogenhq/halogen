// The lane's own check, deleted before the merge: a click that opens an action's modal as its tooltip opens.
import { expect, records, signIn, test } from './support';

for (const browserName of ['webkit', 'chromium'] as const) {
    test.describe(browserName, () => {
        test.use({ browserName, viewport: { width: 1440, height: 900 } });

        test(`a first click on an icon opens its modal, ${browserName}`, async ({ page }) => {
            test.setTimeout(300_000);
            await signIn(page, 'moderator');
            const missed: number[] = [];
            for (let run = 0; run < 60; run += 1) {
                await page.goto('/admin/forge/comments');
                await page.waitForLoadState('networkidle');
                await records(page.getByRole('table', { name: 'Comments', exact: true }))
                    .first()
                    .locator('[data-halogen-button="icon"]')
                    .first()
                    .click();
                await page
                    .getByRole('dialog')
                    .waitFor({ timeout: 2_000 })
                    .catch(() => missed.push(run));
            }
            expect(missed).toEqual([]);
        });
    });
}
