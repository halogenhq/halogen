// The bell's drawer on a writer's phone: a contributor, who reads the panel in Vietnamese, pastes a long URL as the
// title of a draft, which an editor publishes. On a 390 px phone, the drawer fills the screen's width, and the
// notification's body, which holds the title, breaks the URL rather than pushing the drawer wider. The draft's title is
// unique to the run, and the contributor ends with no notifications, as the seed has them.
import { readFileSync } from 'node:fs';

import { expect, logIn, records, test, toast } from './support';

const vi: Record<string, string> = JSON.parse(
    readFileSync(new URL('../resources/lang/halogen/vi.json', import.meta.url), 'utf8'),
);
const BELL = vi['notifications.heading'];
const contributor = 'contributor@example.com';
const PHONE = { width: 390, height: 800 };

test('the drawer fills a phone and breaks a long title', async ({ browser, run }) => {
    const title = `https://the-forge.example/press/${'release-notes-of-the-runtime-'.repeat(3)}${run}`;

    // The contributor writes the draft, which an editor publishes.
    const writer = await browser.newContext();
    const writing = await writer.newPage();
    await logIn(writing, contributor);
    await writing.goto('/admin/forge/posts/create');
    await writing.getByLabel('Title', { exact: true }).fill(title);
    await writing.getByRole('button', { name: vi['resources.form.create'], exact: true }).click();
    await writing.waitForURL(/\/admin\/forge\/posts\/\d+\/edit(\?|$)/);
    await writer.close();
    const editor = await browser.newContext();
    const editing = await editor.newPage();
    await logIn(editing);
    await editing.goto(`/admin/forge/posts?search=${encodeURIComponent(title)}`);
    const posts = editing.getByRole('table', { name: 'Posts', exact: true });
    await records(posts).first().getByRole('button', { name: 'Publish', exact: true }).click();
    await editing
        .getByRole('dialog', { name: 'Publish' })
        .getByRole('button', { name: 'Publish', exact: true })
        .click();
    await toast(editing, 'Published.').waitFor();
    await editor.close();

    // The contributor opens the drawer on a phone.
    const phone = await browser.newContext({ viewport: PHONE, hasTouch: true, isMobile: true });
    const page = await phone.newPage();
    await logIn(page, contributor);
    await page.getByRole('button', { name: new RegExp(`^${BELL}`) }).tap();
    const drawer = page.getByRole('dialog', { name: BELL, exact: true });
    const body = drawer.getByText(title, { exact: true });
    await body.waitFor();
    // The drawer slides in from the side, so it is measured once it has come to rest.
    await drawer.evaluate((element) =>
        Promise.all(
            element
                .getAnimations({ subtree: true })
                .filter((animation) => animation.effect?.getComputedTiming().endTime !== Infinity)
                .map((animation) => animation.finished),
        ),
    );

    const sheet = await drawer.boundingBox();
    expect(sheet?.width, 'the drawer fills the width of the phone').toBeCloseTo(PHONE.width, 0);
    const text = await body.boundingBox();
    expect((text?.x ?? 0) + (text?.width ?? Infinity), 'the body stays within the screen').toBeLessThanOrEqual(
        PHONE.width,
    );
    expect(
        await body.evaluate((element) => element.scrollWidth <= element.clientWidth),
        'and the long title breaks rather than overflowing it',
    ).toBe(true);

    await drawer.getByRole('button', { name: vi['notifications.clear'] }).tap();
    await drawer.getByText(vi['notifications.empty.heading']).waitFor();
    await phone.close();
});
