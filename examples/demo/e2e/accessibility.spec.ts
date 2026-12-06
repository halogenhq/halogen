// The accessibility baseline (WCAG 2.2 AA): axe, whose WCAG 2.2 AA rules include its target-size check, finds no
// serious or critical violation, in light and dark mode, on the login page; the posts' list, create, edit and View
// pages; the Comments queue; the Venue and Subscriber View pages; the Settings page; the Calendar; and each step of the
// Issue wizard. Then the skip link; the focus and the announcement after a visit; the focus on the first invalid field
// after a failed save; `aria-sort`; the focus returning to a dialog's trigger; and the focus after a delete. axe has no
// rule for non-text contrast (WCAG 1.4.11), so the scenarios measure it: in both modes every field's, select's, box's
// and switch's boundary, and the ring of every stop that Tab reaches, stand out at 3:1. Every control is a target of
// at least 24 px, and of 44 px on a phone's coarse pointer (WCAG 2.5.8, DS-10), and under reduced motion popups neither
// slide nor zoom and nothing moves on the dashboard. It creates three categories named for the run, and deletes them.
import type { Page } from '@playwright/test';

import { audit, expect, logIn, test } from './support';

/** The accessible name, or else the text, of the element that has the focus. */
const focused = (page: Page) =>
    page.evaluate(() => {
        const element = document.activeElement;
        return element?.getAttribute('aria-label') ?? element?.id ?? element?.textContent?.trim() ?? '';
    });

async function createCategory(page: Page, name: string) {
    await page.goto('/admin/categories/create');
    await page.getByLabel('Name', { exact: true }).fill(name);
    await page.getByLabel('Slug', { exact: true }).fill(name.toLowerCase().replace(/\W+/g, '-'));
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/categories\/[^/]+\/edit$/);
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
            await page.goto('/admin/posts');
            await audit(page, 'the list');
            const edit = (await page.locator('tbody a[href$="/edit"]').first().getAttribute('href'))!;
            await page.goto('/admin/posts/create');
            await audit(page, 'the create page');
            await page.goto(edit);
            await audit(page, 'the edit page');
            await page.goto(edit.replace(/\/edit$/, ''));
            await audit(page, 'the View page');
            await page.goto('/admin/comments');
            await audit(page, 'the Comments queue');
            for (const resource of ['venues', 'subscribers']) {
                await page.goto(`/admin/${resource}`);
                const view = (await page.locator('tbody a[href$="/edit"]').first().getAttribute('href'))!;
                await page.goto(view.replace(/\/edit$/, ''));
                await audit(page, `a ${resource.slice(0, -1)}'s View page`);
            }
            await page.goto('/admin/settings');
            await audit(page, 'the Settings page');
            await page.goto('/admin/calendar');
            await audit(page, 'the Calendar');
            // The wizard's steps, each opened once the server finds the step before valid; the issue isn't created.
            await page.goto('/admin/issues/create');
            await audit(page, "the Issue wizard's Compose step");
            await compose(page, run);
            await page.getByRole('button', { name: 'Add a section' }).click();
            await page.getByRole('menuitem', { name: 'Story' }).click();
            await page.getByRole('menu').waitFor({ state: 'detached' });
            await audit(page, "the Issue wizard's Sections step with a story");
            // The empty story would fail its step, so the Schedule step opens from a new form.
            await page.goto('/admin/issues/create');
            await compose(page, run);
            await page.getByRole('button', { name: 'Add a section' }).waitFor();
            await page.getByRole('button', { name: 'Next' }).click();
            await page.getByText('Issues go out on Hanoi time').waitFor();
            await audit(page, "the Issue wizard's Schedule step");
        });
    });
}

test('the focus follows visits, saves, dialogs and deletes', async ({ page, run }) => {
    await logIn(page);

    // The skip link is the first stop, and leads past the sidebar to the page's heading.
    await page.goto('/admin/posts');
    await page.locator('tbody tr').first().waitFor();
    await page.keyboard.press('Tab');
    const skip = page.getByRole('link', { name: 'Skip to content' });
    await expect(skip, 'the skip link takes the focus first').toBeFocused();
    await expect(skip, 'the focused skip link shows').toBeVisible();
    await page.keyboard.press('Enter');
    expect(await focused(page), 'the skip link moves the focus to the heading').toBe('halogen-content');
    expect(page.url(), 'the skip link leaves the URL alone').not.toContain('#');

    // A visit moves the focus to the new page's heading, and announces its title.
    await page.locator('[data-slot="sidebar"]').getByRole('link', { name: 'Categories', exact: true }).click();
    await page.waitForURL('/admin/categories');
    await expect(page.locator('h1'), 'a visit focuses the new heading').toBeFocused();
    await expect(page.locator('h1')).toHaveText('Categories');
    await expect(
        page.getByRole('status').filter({ hasText: 'Categories · The Forge' }),
        "a visit announces the new page's title",
    ).toBeVisible();
    await page.goBack();
    await page.waitForURL('/admin/posts');
    await expect(page.locator('h1'), 'going back focuses the heading too').toBeFocused();
    await expect(page.locator('h1')).toHaveText('Posts');

    // Sortable headers say how they sort.
    const header = page.locator('thead th').filter({ has: page.getByRole('button', { name: 'Title' }) });
    await expect(header, 'an unsorted column is aria-sort=none').toHaveAttribute('aria-sort', 'none');
    await header.getByRole('button').click();
    await page.waitForURL(/sort=title/);
    await expect(header, 'the sorted column is aria-sort=ascending').toHaveAttribute('aria-sort', 'ascending');
    expect(
        await page.locator('thead th:not([aria-sort])').count(),
        'a column that does not sort has no aria-sort',
    ).toBeGreaterThan(0);

    // A save that the server rejects, here for a slug that the seeded "News" has, focuses the first invalid field.
    await page.goto('/admin/categories/create');
    await page.getByLabel('Name', { exact: true }).fill('A11y');
    await page.getByLabel('Slug', { exact: true }).fill('news');
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await expect(
        page.getByLabel('Slug', { exact: true }),
        'a failed save focuses the first invalid field',
    ).toBeFocused();
    await expect(page.getByLabel('Slug', { exact: true })).toHaveAttribute('aria-invalid', 'true');
    await audit(page, 'the create page with errors');

    // A dialog returns the focus to its trigger, and a delete moves it to the next row, or else the caption.
    // A delete redirects to the list without its query, so this list has none.
    const prefix = `a11y${run}`;
    for (const suffix of ['a', 'b', 'c']) await createCategory(page, `${prefix}${suffix}`);
    await page.goto('/admin/categories');
    await page.locator('tbody tr').first().waitFor();
    const names = () => page.locator('tbody tr td:nth-child(2)').allInnerTexts();
    const index = (await names()).indexOf(`${prefix}a`);
    const trigger = page.locator('tbody tr').nth(index).getByRole('button', { name: 'Open actions' });
    await trigger.click();
    await page.getByRole('menuitem', { name: 'Delete' }).click();
    await page.getByRole('alertdialog').waitFor();
    await page.keyboard.press('Escape');
    await page.getByRole('alertdialog').waitFor({ state: 'detached' });
    await expect(trigger, 'closing a dialog refocuses its trigger').toBeFocused();

    await trigger.click();
    await page.getByRole('menuitem', { name: 'Delete' }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Delete' }).click();
    await expect(page.locator('tbody')).not.toContainText(`${prefix}a`);
    // The next row, which may come from the next page, or else the previous one.
    const after = await names();
    const expected = after[index] ?? after[index - 1];
    await expect(
        page.locator('tr[data-record-row]:focus').locator('td:nth-child(2)'),
        'a delete focuses the row that took its place',
    ).toHaveText(expected);

    // A bulk delete that leaves the list empty focuses its caption.
    await page.goto(`/admin/categories?search=${prefix}`);
    await page.locator('tbody tr').nth(1).waitFor();
    await page.getByRole('checkbox', { name: 'Select page' }).click();
    await page.getByRole('button', { name: 'Delete selected' }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Delete' }).click();
    await page.getByText('No categories match').waitFor();
    await expect(page.locator('caption'), 'a delete that leaves no row focuses the caption').toBeFocused();
});

/**
 * The controls that a pointer aims at. A link in running text is exempt from WCAG 2.5.8, and so is the sidebar's
 * rail, which the top bar's toggle duplicates.
 */
const CONTROLS = [
    'button:not([data-sidebar="rail"])',
    'input:not([type="hidden"])',
    'select',
    'textarea',
    '[role="checkbox"]',
    '[role="radio"]',
    '[role="switch"]',
    '[role="tab"]',
    '[role="combobox"]',
    '[role="menuitem"]',
    '[role="menuitemcheckbox"]',
    '[role="menuitemradio"]',
    '[role="option"]',
    '[data-sidebar="menu-button"]',
].join(', ');

/**
 * The visible controls whose target is under `min` px either way, each named with its size, once the popups have
 * settled. A control's target is its box together with its `hit-area`, an absolutely positioned `::after` around it.
 * An input in an input group or among a combobox's chips takes the whole box, which hands it a press anywhere in it.
 */
function smallTargets(page: Page, min: number) {
    return page.evaluate(
        async ([selector, min]) => {
            await Promise.all(
                document
                    .getAnimations()
                    // A UI SDK sheet's scroll-driven animations follow its scroll and never finish.
                    .filter(
                        (animation) =>
                            animation.timeline === document.timeline &&
                            animation.effect?.getComputedTiming().endTime !== Infinity,
                    )
                    .map((animation) => animation.finished.catch(() => {})),
            );
            return [...document.querySelectorAll<HTMLElement>(selector)]
                .filter((element) => !element.closest('[aria-hidden="true"], [inert]') && element.checkVisibility())
                .flatMap((element) => {
                    // The 1 px input that UI SDK renders beside a checkbox, switch or radio for the form is no control.
                    const own = element.getBoundingClientRect();
                    if (own.width <= 1 || own.height <= 1) return [];
                    const group = element.closest('[data-slot="input-group"], [data-slot="combobox-chips"]');
                    const box = group?.getBoundingClientRect() ?? own;
                    const after = getComputedStyle(element, '::after');
                    const px = (value: string) => Number.parseFloat(value) || 0;
                    const hit = after.content !== 'none' && after.position === 'absolute';
                    const width = Math.max(box.width, hit ? own.width - px(after.left) - px(after.right) : 0);
                    const height = Math.max(box.height, hit ? own.height - px(after.top) - px(after.bottom) : 0);
                    if (width >= min - 0.5 && height >= min - 0.5) return [];
                    const name = element.getAttribute('aria-label') || element.textContent?.trim() || element.id;
                    const role = element.getAttribute('role') ?? element.tagName.toLowerCase();
                    return [`${role} "${name}" ${Math.round(width)}x${Math.round(height)}`];
                });
        },
        [CONTROLS, min] as const,
    );
}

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
 * input group or among a combobox's chips is bounded by the group. Colors are read through a canvas, which turns any
 * CSS color into sRGB.
 */
function faintIndicators(page: Page, focus = false) {
    return page.evaluate(
        async ([selector, focus]) => {
            // The transitions that the focus starts begin with the next frame.
            for (let frame = 0; frame < 2; frame++) await new Promise(requestAnimationFrame);
            await Promise.all(
                document
                    .getAnimations()
                    // A UI SDK sheet's scroll-driven animations follow its scroll and never finish.
                    .filter(
                        (animation) =>
                            animation.timeline === document.timeline &&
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
                /** An outline, or else a shadow with a spread and no blur, as a field's ring is. */
                const ringOf = (node: Element) => {
                    const style = getComputedStyle(node);
                    if (style.outlineStyle !== 'none' && Number.parseFloat(style.outlineWidth) > 0)
                        return style.outlineColor;
                    return style.boxShadow
                        .split(/,(?![^(]*\))/)
                        .map((layer) => /^(.+\))\s+\S+\s+\S+\s+0px\s+([\d.]+)px$/.exec(layer.trim()))
                        .find((layer) => layer && Number(layer[2]) > 0 && rgba(layer[1])[3] > 0)?.[1];
                };
                // An input group, a combobox's chips or an editor's frame rings the field inside it.
                let ringed: Element | null = element;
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
                    const box = element.closest('[data-slot="input-group"], [data-slot="combobox-chips"]') ?? element;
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
    await page.locator('body').focus();
    for (let stop = 0; stop < stops; stop++) {
        await page.keyboard.press('Tab');
        for (const finding of await faintIndicators(page, true)) faint.add(finding);
    }
    return [...faint];
}

/**
 * Walks the views that hold every kind of control: the dashboard, the posts' list with its pagination, a row's
 * actions menu and the Publish dialog, the post form with its toggle, radios and toggle buttons, the Staff form's tabs and
 * its Role select's options, and the Settings page. `check` measures each view.
 */
async function walkControls(page: Page, check: (view: string) => Promise<void>) {
    await page.goto('/admin');
    await check('the dashboard');
    await page.goto('/admin/posts');
    await page.locator('tbody tr').first().waitFor();
    await check("the posts' list");
    const draft = page
        .locator('tbody tr[data-record-row]')
        .filter({ has: page.getByRole('button', { name: 'Publish', exact: true }) })
        .first();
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
    await page.goto('/admin/posts/create');
    await check('the post form');
    await page.goto('/admin/staff/create');
    await check('the Staff form');
    await page.getByRole('combobox', { name: 'Role', exact: true }).click();
    await page.getByRole('listbox').waitFor();
    await check("the Role select's options");
    await page.keyboard.press('Escape');
    await page.goto('/admin/settings');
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
        await logIn(page);
        expect(await page.evaluate(() => matchMedia('(pointer: coarse)').matches), 'the pointer is coarse').toBe(true);
        await walkControls(page, async (view) =>
            expect.soft(await smallTargets(page, 44), `every control on ${view} is 44 px`).toEqual([]),
        );
        await page.getByRole('button', { name: 'Toggle Sidebar' }).click();
        await page.locator('[data-sidebar="sidebar"][data-mobile="true"]').waitFor();
        expect.soft(await smallTargets(page, 44), 'every control in the sidebar is 44 px').toEqual([]);
    });
});

test.describe('with reduced motion', () => {
    test.use({ reducedMotion: 'reduce' });

    /** What moves `locator` as it opens: its slide, its zoom and how long it takes. */
    const motion = (locator: ReturnType<Page['locator']>) =>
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
        await page.goto('/admin/posts');
        await page.locator('tbody tr').first().waitFor();
        const draft = page
            .locator('tbody tr[data-record-row]')
            .filter({ has: page.getByRole('button', { name: 'Publish', exact: true }) })
            .first();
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

        await page.goto('/admin/settings');
        await page.getByRole('button', { name: 'Invite staff' }).click();
        const sheet = await motion(page.getByRole('dialog'));
        expect(sheet.transition, 'the sheet only fades').toBe('opacity');

        // The charts draw at once: no animation runs on the dashboard once it has loaded.
        await page.goto('/admin');
        await page.locator('.recharts-surface').first().waitFor();
        // A widget that is still loading pulses its skeletons, which the page shows until each widget has drawn.
        await expect(page.locator('[data-slot=skeleton]')).toHaveCount(0);
        expect(
            await page.evaluate(() =>
                document.getAnimations().filter((animation) => animation.playState === 'running'),
            ),
            'nothing moves on the dashboard',
        ).toEqual([]);
    });
});
