// The accessibility baseline (WCAG 2.2 AA): axe, whose WCAG 2.2 AA rules include its target-size check, finds no
// serious or critical violation, in light and dark mode, on the login and the forgotten password pages; the dashboard;
// the posts' list, create, edit and View pages; the Comments queue with its filters' popover, and on a phone its View
// sheet; the Venue and Subscriber View pages; a writer's edit page with its relation managers; the Settings page; the
// Calendar; each step of the Issue wizard; the error page; the Publish modal, the delete confirmation, the command
// palette and a toast. Then the skip link; the focus and the announcement after a visit; the focus on the first invalid
// field after a failed save; `aria-sort`; the focus returning to a dialog's trigger; and the focus after a delete. axe
// has no rule for non-text contrast (WCAG 1.4.11), so the scenarios measure it: in both modes every field's, select's,
// box's and switch's boundary, and the ring of every stop that Tab reaches, stand out at 3:1. Every control is a target
// of at least 24 px, and of 44 px on a phone's coarse pointer (WCAG 2.5.8, DS-10), and under reduced motion popups
// neither slide nor zoom and nothing moves on the dashboard. It creates three categories named for the run, and deletes
// them.
import type { Locator, Page } from '@playwright/test';

import { audit, cards, expect, logIn, navigation, records, smallTargets, test, toast } from './support';

/** The href of the first record's first link in `resource`'s table or cards, which leads to the record's edit page. */
const editLink = async (page: Page, resource: string) =>
    (await records(page.getByRole('table', { name: resource, exact: true }))
        .or(cards(page, resource))
        .first()
        .getByRole('link')
        .first()
        .getAttribute('href'))!;

/** The accessible name, or else the text, of the element that has the focus. */
const focused = (page: Page) =>
    page.evaluate(() => {
        const element = document.activeElement;
        return element?.getAttribute('aria-label') ?? element?.id ?? element?.textContent?.trim() ?? '';
    });

async function createCategory(page: Page, name: string) {
    await page.goto('/admin/forge/categories?create=1');
    await page.getByLabel('Name', { exact: true }).fill(name);
    await page.getByLabel('Slug', { exact: true }).fill(name.toLowerCase().replace(/\W+/g, '-'));
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL('/admin/forge/categories');
}

/** Fills the Issue wizard's first step, which the server finds valid, and opens the next. */
async function compose(page: Page, run: string) {
    await page.getByLabel('Number', { exact: true }).fill(String(1000 + (Number.parseInt(run, 36) % 1_000_000)));
    await page.getByLabel('Subject', { exact: true }).fill(`Accessible issue ${run}`);
    await page.getByRole('button', { name: 'Next' }).click();
}

for (const colorScheme of ['light', 'dark'] as const) {
    test.describe(`in ${colorScheme} mode`, () => {
        test.use({ colorScheme });

        test('axe finds no serious violation', async ({ page, run }) => {
            await page.goto('/admin/login');
            await audit(page, 'the login page');
            await logIn(page);
            await page.goto('/admin/forge/posts');
            await audit(page, 'the list');
            const edit = await editLink(page, 'Posts');
            await page.goto('/admin/forge/posts/create');
            await audit(page, 'the create page');
            await page.goto(edit);
            await audit(page, 'the edit page');
            await page.goto(edit.replace(/\/edit$/, ''));
            await audit(page, 'the View page');
            await page.goto('/admin/forge/comments');
            await audit(page, 'the Comments queue');
            for (const resource of ['Venues', 'Subscribers']) {
                await page.goto(`/admin/forge/${resource.toLowerCase()}`);
                const view = await editLink(page, resource);
                await page.goto(view.replace(/\/edit$/, ''));
                await audit(page, `a ${resource.slice(0, -1).toLowerCase()}'s View page`);
            }
            await page.goto('/admin/forge/website/settings');
            await audit(page, 'the Settings page');
            await page.goto('/admin/forge/calendar');
            await audit(page, 'the Calendar');
            // The wizard's steps, each opened once the server finds the step before valid; the issue isn't created.
            await page.goto('/admin/forge/issues/create');
            await audit(page, "the Issue wizard's Compose step");
            await compose(page, run);
            await page.getByRole('button', { name: 'Add a section' }).click();
            await page.getByRole('menuitem', { name: 'Story' }).click();
            await page.getByRole('menu').waitFor({ state: 'detached' });
            await audit(page, "the Issue wizard's Sections step with a story");
            // The empty story would fail its step, so the Schedule step opens from a new form.
            await page.goto('/admin/forge/issues/create');
            await compose(page, run);
            await page.getByRole('button', { name: 'Add a section' }).waitFor();
            await page.getByRole('button', { name: 'Next' }).click();
            await page.getByText('Issues go out on Hanoi time').waitFor();
            await audit(page, "the Issue wizard's Schedule step");
        });
    });
}

for (const colorScheme of ['light', 'dark'] as const) {
    test.describe(`in ${colorScheme} mode`, () => {
        test.use({ colorScheme });

        test('axe finds no serious violation on the dashboard, the error page and the overlays', async ({
            browser,
            page,
            errors,
            browserName,
        }) => {
            errors.allow(/404/);
            // axe opens a page of its own in the context, which a page that `browser.newPage()` opened has none of.
            const guest = await (await browser.newContext({ colorScheme })).newPage();
            await guest.goto('/admin/forgot-password');
            await audit(guest, 'the forgotten password page');
            await guest.context().close();

            await logIn(page);
            await page.goto('/admin/forge');
            // The widgets load as they scroll into view, and the comment queue's rows grow once their selects load.
            for (const region of await page.getByRole('region').all()) await region.scrollIntoViewIfNeeded();
            await expect(page.getByRole('status', { name: /^Loading / })).toHaveCount(0);
            const queue = page.getByRole('region', { name: 'Pending comments', exact: true });
            await expect(queue.getByRole('combobox', { name: 'Status' })).toHaveCount(10);
            // axe measures a target by its box alone, while the queue's dates take a press on the `hit-area` around
            // them, which packs them closer than its rule allows; `smallTargets` measures them with it, in this file's
            // walk of the dashboard and at every width in `reflow.spec.ts`.
            await audit(page, 'the dashboard', ['target-size']);
            await page.goto('/admin/forge/staff?search=author%40example.com');
            await records(page.getByRole('table', { name: 'Staff', exact: true }))
                .first()
                .getByRole('link')
                .first()
                .click();
            await page.waitForURL(/\/staff\/\d+\/edit/);
            await page.getByRole('region', { name: 'Related records' }).scrollIntoViewIfNeeded();
            await page.getByRole('region', { name: 'Related records' }).getByRole('table').first().waitFor();
            await audit(page, "a writer's edit page with the relation managers");
            await page.goto('/admin/forge/posts/999999999');
            await audit(page, 'the error page');

            await page.goto('/admin/forge/comments');
            await page.getByRole('button', { name: /^Filters/ }).click();
            await page.getByRole('dialog').getByRole('textbox', { name: 'From', exact: true }).waitFor();
            await audit(page, "the filters' popover");
            await page.keyboard.press('Escape');
            await page.getByRole('dialog').waitFor({ state: 'detached' });

            await page.goto('/admin/forge/posts');
            const draft = records(page.getByRole('table', { name: 'Posts', exact: true }))
                .filter({ has: page.getByRole('button', { name: 'Publish', exact: true }) })
                .first();
            await draft.getByRole('button', { name: 'Publish', exact: true }).click();
            await page.getByRole('dialog', { name: 'Publish' }).getByText('Leave it empty to publish now.').waitFor();
            await audit(page, 'the Publish modal');
            await page.keyboard.press('Escape');
            await page.getByRole('dialog').waitFor({ state: 'detached' });
            await draft.getByRole('button', { name: 'Open actions' }).click();
            await page.getByRole('menuitem', { name: 'Delete' }).click();
            await page.getByRole('alertdialog').waitFor();
            await audit(page, 'the delete confirmation');
            await page.keyboard.press('Escape');
            await page.getByRole('alertdialog').waitFor({ state: 'detached' });
            await page.keyboard.press('ControlOrMeta+k');
            await page.getByRole('dialog', { name: 'Command palette' }).waitFor();
            await audit(page, 'the command palette');
            await page.keyboard.press('Escape');

            // WebKit knows no clipboard-write permission, and writes to the clipboard on a click without one.
            await page
                .context()
                .grantPermissions(browserName === 'webkit' ? ['clipboard-read'] : ['clipboard-read', 'clipboard-write']);
            await page.goto('/admin/forge/posts/1');
            await page.getByRole('button', { name: 'Copy Slug' }).click();
            await toast(page, 'Copied to the clipboard').waitFor();
            await audit(page, 'a toast');
        });

        test("axe finds no serious violation in a phone's View sheet", async ({ browser }) => {
            const context = await browser.newContext({
                colorScheme,
                viewport: { width: 390, height: 844 },
                isMobile: true,
                hasTouch: true,
            });
            const page = await context.newPage();
            await logIn(page);
            await page.goto('/admin/forge/comments');
            await page.getByRole('button', { name: 'View', exact: true }).click();
            await page.getByRole('dialog').getByRole('textbox', { name: 'From', exact: true }).waitFor();
            await audit(page, "a phone's View sheet");
            await context.close();
        });
    });
}

test('the focus follows visits, saves, dialogs and deletes', async ({ page, errors, run }) => {
    // The taken slug checks itself as the user leaves it, and the server answers 422.
    errors.allow(/status of 422/);
    await logIn(page);

    // The skip link is the first stop, and leads past the sidebar to the page's heading.
    await page.goto('/admin/forge/posts');
    await records(page.getByRole('table', { name: 'Posts', exact: true }))
        .first()
        .waitFor();
    await page.keyboard.press('Tab');
    const skip = page.getByRole('link', { name: 'Skip to content' });
    await expect(skip, 'the skip link takes the focus first').toBeFocused();
    await expect(skip, 'the focused skip link shows').toBeVisible();
    await page.keyboard.press('Enter');
    expect(await focused(page), 'the skip link moves the focus to the heading').toBe('halogen-content');
    expect(page.url(), 'the skip link leaves the URL alone').not.toContain('#');

    // A visit moves the focus to the new page's heading, and announces its title.
    const heading = page.getByRole('heading', { level: 1 });
    await navigation(page).getByRole('link', { name: 'Categories', exact: true }).click();
    await page.waitForURL('/admin/forge/categories');
    await expect(heading, 'a visit focuses the new heading').toBeFocused();
    await expect(heading).toHaveText('Categories');
    await expect(
        page.getByRole('status').filter({ hasText: 'Categories · The Forge' }),
        "a visit announces the new page's title",
    ).toBeVisible();
    await page.goBack();
    await page.waitForURL('/admin/forge/posts');
    await expect(heading, 'going back focuses the heading too').toBeFocused();
    await expect(heading).toHaveText('Posts');

    // Sortable headers say how they sort.
    const header = page.getByRole('columnheader', { name: 'Title', exact: true });
    await expect(header, 'an unsorted column is aria-sort=none').toHaveAttribute('aria-sort', 'none');
    await header.getByRole('button').click();
    await page.waitForURL(/sort=title/);
    await expect(header, 'the sorted column is aria-sort=ascending').toHaveAttribute('aria-sort', 'ascending');
    expect(
        await page
            .getByRole('columnheader')
            .evaluateAll((headers) => headers.filter((header) => !header.hasAttribute('aria-sort')).length),
        'a column that does not sort has no aria-sort',
    ).toBeGreaterThan(0);

    // A save that the server rejects, here for a slug that the seeded "News" has, focuses the first invalid field.
    await page.goto('/admin/forge/categories?create=1');
    await page.getByLabel('Name', { exact: true }).fill('A11y');
    await page.getByLabel('Slug', { exact: true }).fill('news');
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await expect(
        page.getByLabel('Slug', { exact: true }),
        'a failed save focuses the first invalid field',
    ).toBeFocused();
    await expect(page.getByLabel('Slug', { exact: true })).toHaveAttribute('aria-invalid', 'true');
    await audit(page, 'the create modal with errors');

    // A dialog returns the focus to its trigger, and a delete moves it to the next row, or else the caption.
    // A delete redirects to the list without its query, so this list has none.
    const prefix = `a11y${run}`;
    for (const suffix of ['a', 'b', 'c']) await createCategory(page, `${prefix}${suffix}`);
    await page.goto('/admin/forge/categories');
    const categories = page.getByRole('table', { name: 'Categories', exact: true });
    await records(categories).first().waitFor();
    const names = async () =>
        Promise.all((await records(categories).all()).map((row) => row.getByRole('cell').nth(1).innerText()));
    const index = (await names()).indexOf(`${prefix}a`);
    const trigger = records(categories).nth(index).getByRole('button', { name: 'Open actions' });
    await trigger.click();
    await page.getByRole('menuitem', { name: 'Delete' }).click();
    await page.getByRole('alertdialog').waitFor();
    await page.keyboard.press('Escape');
    await page.getByRole('alertdialog').waitFor({ state: 'detached' });
    await expect(trigger, 'closing a dialog refocuses its trigger').toBeFocused();

    await trigger.click();
    await page.getByRole('menuitem', { name: 'Delete' }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Delete' }).click();
    await expect(categories).not.toContainText(`${prefix}a`);
    // The next row, which may come from the next page, or else the previous one.
    const after = await names();
    const expected = after[index] ?? after[index - 1];
    await expect(
        records(categories).filter({ has: page.getByRole('cell', { name: expected, exact: true }) }),
        'a delete focuses the row that took its place',
    ).toBeFocused();

    // A bulk delete that leaves the list empty focuses its caption. The sections' list searches in the browser from
    // its first paint, so Select page selects the two sections that the search finds.
    await page.goto(`/admin/forge/categories?search=${prefix}`);
    await page.getByRole('checkbox', { name: 'Select page' }).click();
    await page.getByRole('button', { name: 'Delete selected' }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Delete' }).click();
    await page.getByText('No categories match').waitFor();
    await expect(categories.getByRole('caption'), 'a delete that leaves no row focuses the caption').toBeFocused();
});

/**
 * The controls whose look identifies them, apart from a text label: fields, selects, checkboxes, radios and switches.
 * A disabled control is exempt from WCAG 1.4.11.
 */
const BOUNDED = [
    'input:not([type="hidden"])',
    'select',
    'textarea',
    '[role="checkbox"]',
    '[role="radio"]',
    '[role="switch"]',
    '[role="combobox"]',
]
    .map((selector) => `${selector}:not(:disabled, [aria-disabled="true"], [data-disabled])`)
    .join(', ');

/**
 * What falls under 3:1 against the colors around it (WCAG 1.4.11), each named with its ratio: with `focus`, the ring
 * of the element that has the focus, against what is behind it; otherwise every visible control's boundary, its border
 * or, where that is transparent, its fill (a switch's track, a checked box), against what is behind it. An input in an
 * input group, among a combobox's chips or among a date's or a time's segments is bounded by the group. Colors are read
 * through a canvas, which turns any CSS color into sRGB.
 */
function faintIndicators(page: Page, focus = false) {
    return page.evaluate(
        async ([selector, focus]) => {
            // The transitions that the focus starts begin with the next frame.
            for (let frame = 0; frame < 2; frame++) await new Promise(requestAnimationFrame);
            await Promise.all(
                document
                    .getAnimations()
                    // A UI SDK sheet's scroll-driven animations follow its scroll and never finish, and a paused one,
                    // as a popup's viewport holds, never ends on its own.
                    .filter(
                        (animation) =>
                            animation.timeline === document.timeline &&
                            animation.playState !== 'paused' &&
                            animation.effect?.getComputedTiming().endTime !== Infinity,
                    )
                    .map((animation) => animation.finished.catch(() => {})),
            );
            const context = document.createElement('canvas').getContext('2d', { willReadFrequently: true })!;
            const rgba = (color: string) => {
                context.clearRect(0, 0, 1, 1);
                context.fillStyle = color;
                context.fillRect(0, 0, 1, 1);
                const [r, g, b, a] = context.getImageData(0, 0, 1, 1).data;
                return [r, g, b, a / 255];
            };
            const over = ([r, g, b, a]: number[], [R, G, B]: number[]) => [
                r * a + R * (1 - a),
                g * a + G * (1 - a),
                b * a + B * (1 - a),
                1,
            ];
            /** The opaque color behind `element`: its ancestors' backgrounds, laid over one another. */
            const behind = (element: Element) => {
                const layers: number[][] = [];
                for (let node = element.parentElement; node; node = node.parentElement) {
                    const layer = rgba(getComputedStyle(node).backgroundColor);
                    if (layer[3] > 0) layers.push(layer);
                    if (layer[3] >= 1) break;
                }
                return layers.reduceRight((below, layer) => over(layer, below), [255, 255, 255, 1]);
            };
            const luminance = (color: number[]) => {
                const [r, g, b] = color.map((channel) => {
                    const value = channel / 255;
                    return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
                });
                return 0.2126 * r + 0.7152 * g + 0.0722 * b;
            };
            const ratio = (a: number[], b: number[]) => {
                const [x, y] = [luminance(a), luminance(b)];
                return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
            };
            /** The frame around `element`, as `smallTargets` finds it, which draws the input's boundary. */
            const inputGroup = (element: Element) => {
                for (
                    let node = element.parentElement, depth = 0;
                    node && depth < 2;
                    node = node.parentElement, depth++
                ) {
                    const frame =
                        node.matches(':is([role="group"], [role="toolbar"]):not([aria-label], [aria-labelledby])') ||
                        node.matches('[role="group"]:has(> [role="spinbutton"])');
                    if (frame && Number.parseFloat(getComputedStyle(node).borderTopWidth) > 0) return node;
                }
                return null;
            };
            const name = (element: Element) => {
                const label = element.getAttribute('aria-label') || element.textContent?.trim() || element.id;
                return `${element.getAttribute('role') ?? element.tagName.toLowerCase()} "${label.slice(0, 40)}"`;
            };

            if (focus) {
                const element = document.activeElement;
                if (!element || element === document.body) return [];
                // The last stop in a date field is its picker's button, which the browser rings itself.
                if (
                    element.matches(
                        'input:is([type="date"], [type="datetime-local"], [type="time"]):not(:focus-visible)',
                    )
                )
                    return [];
                /**
                 * An outline, or else a shadow with no blur that draws a line: a spread, as a field's ring has, or an
                 * inset offset, as a record row's cells draw their share of the row's ring.
                 */
                const ringOf = (node: Element) => {
                    const style = getComputedStyle(node);
                    if (style.outlineStyle !== 'none' && Number.parseFloat(style.outlineWidth) > 0)
                        return style.outlineColor;
                    return style.boxShadow
                        .split(/,(?![^(]*\))/)
                        .map((layer) =>
                            /^(.+\))\s+(-?[\d.]+)px\s+(-?[\d.]+)px\s+0px\s+([\d.]+)px(\s+inset)?$/.exec(layer.trim()),
                        )
                        .find(
                            (layer) =>
                                layer &&
                                (Number(layer[4]) > 0 || (!!layer[5] && (Number(layer[2]) || Number(layer[3])))) &&
                                rgba(layer[1])[3] > 0,
                        )?.[1];
                };
                // An input group, a combobox's chips or an editor's frame rings the field inside it, and a record
                // row's cells ring the row, since its pinned cells would paint over a ring of its own.
                let ringed: Element | null = element instanceof HTMLTableRowElement ? element.cells[0] : element;
                let ring: string | undefined;
                for (let depth = 0; ringed && depth < 4 && !ring; depth++) {
                    ring = ringOf(ringed);
                    if (!ring) ringed = ringed.parentElement;
                }
                if (!ring || !ringed) return [`${name(element)} shows no focus`];
                const back = behind(ringed);
                const value = ratio(over(rgba(ring), back), back);
                return value >= 2.995 ? [] : [`${name(element)}'s focus ring ${value.toFixed(2)}:1`];
            }

            return [...document.querySelectorAll<HTMLElement>(selector)]
                .filter((element) => !element.closest('[aria-hidden="true"], [inert]') && element.checkVisibility())
                .flatMap((element) => {
                    // The 1 px input that UI SDK renders beside a checkbox, switch or radio for the form is no control.
                    const own = element.getBoundingClientRect();
                    if (own.width <= 1 || own.height <= 1) return [];
                    const box = inputGroup(element) ?? element;
                    const style = getComputedStyle(box);
                    const back = behind(box);
                    const border = rgba(style.borderTopColor);
                    const edge =
                        Number.parseFloat(style.borderTopWidth) > 0 && border[3] > 0
                            ? border
                            : rgba(style.backgroundColor);
                    const value = ratio(over(edge, back), back);
                    return value >= 2.995 ? [] : [`${name(element)}'s boundary ${value.toFixed(2)}:1`];
                });
        },
        [BOUNDED, focus] as const,
    );
}

/** Tabs through up to `stops` stops of the view, and returns every focus ring under 3:1 on the way. */
async function faintFocusRings(page: Page, stops = 40) {
    const faint = new Set<string>();
    await page.evaluate(() => document.body.focus());
    for (let stop = 0; stop < stops; stop++) {
        await page.keyboard.press('Tab');
        for (const finding of await faintIndicators(page, true)) faint.add(finding);
    }
    return [...faint];
}

/**
 * Walks the views that hold every kind of control: the dashboard, the posts' list with its pagination, a row's or,
 * on a phone, a card's actions menu and the Publish dialog, the post form with its toggle, radios and toggle buttons,
 * the Staff form's tabs and its Role select's options, and the Settings page. `check` measures each view.
 */
async function walkControls(page: Page, check: (view: string) => Promise<void>) {
    await page.goto('/admin/forge');
    await check('the dashboard');
    await page.goto('/admin/forge/posts');
    // A phone shows the posts as cards.
    const posts = records(page.getByRole('table', { name: 'Posts', exact: true })).or(cards(page, 'Posts'));
    await posts.first().waitFor();
    await check("the posts' list");
    const draft = posts.filter({ has: page.getByRole('button', { name: 'Publish', exact: true }) }).first();
    await draft.getByRole('button', { name: 'Open actions' }).click();
    await page.getByRole('menu').waitFor();
    await check("a row's actions menu");
    await page.keyboard.press('Escape');
    await page.getByRole('menu').waitFor({ state: 'detached' });
    await draft.getByRole('button', { name: 'Publish', exact: true }).click();
    await page.getByRole('dialog').waitFor();
    await check('the Publish dialog');
    await page.keyboard.press('Escape');
    await page.getByRole('dialog').waitFor({ state: 'detached' });
    await page.goto('/admin/forge/posts/create');
    await check('the post form');
    await page.goto('/admin/forge/staff/create');
    await check('the Staff form');
    await page.getByRole('combobox', { name: 'Role', exact: true }).click();
    await page.getByRole('listbox').waitFor();
    await check("the Role select's options");
    await page.keyboard.press('Escape');
    await page.goto('/admin/forge/website/settings');
    await check('the Settings page');
}

for (const colorScheme of ['light', 'dark'] as const) {
    test.describe(`in ${colorScheme} mode`, () => {
        test.use({ colorScheme });

        test('boundaries and focus rings stand out at 3:1', async ({ page }) => {
            await logIn(page);
            await walkControls(page, async (view) => {
                expect.soft(await faintIndicators(page), `every boundary on ${view} is 3:1`).toEqual([]);
                // Tabbing on would close a popup, whose items show focus as a fill rather than a ring.
                if (/menu|options/.test(view)) return;
                expect.soft(await faintFocusRings(page), `every focus ring on ${view} is 3:1`).toEqual([]);
            });
        });
    });
}

test('no control is under 24 px', async ({ page }) => {
    await logIn(page);
    await walkControls(page, async (view) =>
        expect.soft(await smallTargets(page, 24), `no control on ${view} is under 24 px`).toEqual([]),
    );
});

test.describe('on a phone', () => {
    test.use({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });

    test('every control is a 44 px target', async ({ page }) => {
        await page.goto('/admin/login');
        expect(await page.evaluate(() => matchMedia('(pointer: coarse)').matches), 'the pointer is coarse').toBe(true);
        await page.getByLabel('Password', { exact: true }).waitFor();
        expect.soft(await smallTargets(page, 44), 'every control on the login page is 44 px').toEqual([]);
        await logIn(page);
        await walkControls(page, async (view) =>
            expect.soft(await smallTargets(page, 44), `every control on ${view} is 44 px`).toEqual([]),
        );
        await page.getByRole('button', { name: 'Toggle Sidebar' }).click();
        await page.getByRole('dialog', { name: 'Sidebar' }).waitFor();
        expect.soft(await smallTargets(page, 44), 'every control in the sidebar is 44 px').toEqual([]);
    });
});

test.describe('with reduced motion', () => {
    test.use({ reducedMotion: 'reduce' });

    /** What moves `locator` as it opens: its slide, its zoom and how long it takes. */
    const motion = (locator: Locator) =>
        locator.evaluate((element) => {
            const style = getComputedStyle(element);
            return {
                slide: [
                    style.getPropertyValue('--tw-enter-translate-x'),
                    style.getPropertyValue('--tw-enter-translate-y'),
                ],
                zoom: style.getPropertyValue('--tw-enter-scale'),
                transition: style.transitionProperty,
                durations: element.getAnimations().map((animation) => animation.effect!.getComputedTiming().duration),
            };
        });

    test('dialogs, menus and sheets neither slide nor zoom', async ({ page }) => {
        await logIn(page);
        await page.goto('/admin/forge/posts');
        const posts = records(page.getByRole('table', { name: 'Posts', exact: true }));
        await posts.first().waitFor();
        const draft = posts.filter({ has: page.getByRole('button', { name: 'Publish', exact: true }) }).first();
        await draft.getByRole('button', { name: 'Open actions' }).click();
        const menu = await motion(page.getByRole('menu'));
        expect(menu.slide, 'the menu does not slide').toEqual(['0', '0']);
        expect(menu.zoom, 'the menu does not zoom').toBe('1');
        expect(Math.max(0, ...menu.durations.map(Number)), 'the menu fades within 100 ms').toBeLessThanOrEqual(100);
        await page.getByRole('menuitem', { name: 'Delete' }).click();
        const dialog = await motion(page.getByRole('alertdialog'));
        expect(dialog.slide, 'the dialog does not slide').toEqual(['0', '0']);
        expect(dialog.zoom, 'the dialog does not zoom').toBe('1');
        await page.keyboard.press('Escape');
        await page.getByRole('alertdialog').waitFor({ state: 'detached' });

        await page.goto('/admin/forge/website/settings');
        await page.getByRole('button', { name: 'Tools' }).click();
        await page.getByRole('menuitem', { name: 'Invite staff' }).click();
        const sheet = await motion(page.getByRole('dialog'));
        expect(sheet.transition, 'the sheet only fades').toBe('opacity');

        // The charts draw at once: no animation runs on the dashboard once it has loaded.
        await page.goto('/admin/forge');
        // A chart loads once it scrolls into view.
        for (const name of ['New subscribers', 'Published posts by section']) {
            const chart = page.getByRole('region', { name });
            await chart.scrollIntoViewIfNeeded();
            await chart.getByRole('img', { includeHidden: true }).waitFor();
        }
        // A widget that is still loading pulses its skeletons, which the page shows until each widget has drawn.
        await expect(page.getByRole('status', { name: /^Loading / })).toHaveCount(0);
        expect(
            await page.evaluate(() =>
                document.getAnimations().filter((animation) => animation.playState === 'running'),
            ),
            'nothing moves on the dashboard',
        ).toEqual([]);
    });
});
