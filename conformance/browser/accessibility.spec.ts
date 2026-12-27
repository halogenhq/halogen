// The accessibility baseline (WCAG 2.2 AA), in Chromium: axe, in light and dark mode, finds no violation on every
// kind of page and overlay, nor in each state of the assistant, which The Forge's script answers: open, while it
// answers, an answer with a screen and a step opened, a proposal that waits, declined and approved, a saved screen, and
// on a phone; the admin's approval of the pending comments is undone from its step, which leaves the seed as it was;
// every checkbox's, radio's and switch's boundary and every focus ring stand out at 3:1 (WCAG 1.4.11), and every
// field's too for a user who asks for more contrast, which axe has no rule for; a value's tooltip, whose `hit-area` axe can't measure, is a 24 px
// target (WCAG 2.5.8); and under reduced motion popups neither slide nor zoom and nothing moves on the dashboard.
// `focus-and-announcements.spec.ts` holds the focus, in WebKit too.
import type { Locator, Page } from '@playwright/test';

import { fill, words } from './forge';
import {
    answers,
    ask,
    audit,
    cards,
    closingPattern,
    expect,
    hold,
    nextMeetup,
    openAssistant,
    records,
    runRowAction,
    script,
    signIn,
    test,
    toast,
} from './support';

const en = words('en');
const APPROVE = script.questions.find((each) => each.ask.startsWith('Approve the pending comments'))!.ask;

/** The path of the first record's first link in `resource`'s table or cards, which leads to the record's edit page. */
const editLink = async (page: Page, resource: string) =>
    (await records(page.getByRole('table', { name: resource, exact: true }))
        .or(cards(page, resource))
        .first()
        .getByRole('link')
        .first()
        .getAttribute('href'))!.split('?')[0];

/** Fills the Issue wizard's first step, which the server finds valid, and opens the next. */
async function compose(page: Page, run: string) {
    await page.getByLabel('Number', { exact: true }).fill(String(1000 + (Number.parseInt(run, 36) % 1_000_000)));
    await page.getByLabel('Subject', { exact: true }).fill(`Accessible issue ${run}`);
    await page.getByRole('button', { name: 'Next' }).click();
}

for (const colorScheme of ['light', 'dark'] as const) {
    test.describe(`in ${colorScheme} mode`, () => {
        test.use({ colorScheme });

        test('axe finds no violation', async ({ page, run }) => {
            await page.goto('/admin/login');
            await audit(page, 'the login page');
            await signIn(page, 'admin');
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
            for (const view of ['month', 'week', 'agenda']) {
                await page.goto(`/admin/forge/meetups?layout=calendar&calendar=${view}&date=${nextMeetup()}`);
                await page.locator('[data-date]').first().waitFor();
                await audit(page, `the meetups' ${view}`);
            }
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
            await page.getByText('Sent on Hanoi time').waitFor();
            await audit(page, "the Issue wizard's Schedule step");
        });
    });
}

for (const colorScheme of ['light', 'dark'] as const) {
    test.describe(`in ${colorScheme} mode`, () => {
        test.use({ colorScheme });

        test('axe finds no violation on the dashboard, the error page and the overlays', async ({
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

            await signIn(page, 'admin');
            await page.goto('/admin/forge');
            // The widgets load as they scroll into view, and the comment queue's ten rows with them.
            for (const region of await page.getByRole('region').all()) await region.scrollIntoViewIfNeeded();
            await expect(page.getByRole('status', { name: /^Loading / })).toHaveCount(0);
            const queue = page.getByRole('region', { name: 'Pending comments', exact: true });
            await expect(queue.getByRole('cell', { name: 'Pending', exact: true })).toHaveCount(10);
            // axe measures a target by its box alone, while the queue's dates take a press on the `hit-area` around
            // them, which packs them closer than its rule allows; the tooltip's test below measures them with it.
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
                .filter({ has: page.getByText('Draft', { exact: true }) })
                .first();
            await runRowAction(draft, 'Publish');
            await page.getByRole('dialog', { name: 'Publish' }).getByText('Leave empty to use the current time').waitFor();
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

        test("axe finds no violation in the assistant's states", async ({ page }) => {
            await signIn(page, 'admin');
            await page.goto('/admin/forge');
            const panel = await openAssistant(page, en);
            await audit(page, 'the assistant, open');

            // While it answers: the request waits, so the question and the working row stay.
            const release = await hold(page, '**/admin/forge/assistant/conversations');
            const composer = panel.getByRole('textbox', { name: en['assistant.composer.label'], exact: true });
            const stop = panel.getByRole('button', { name: en['assistant.stop'], exact: true });
            await composer.fill('What waits for a review?');
            await composer.press('Enter');
            await expect(stop).toBeVisible();
            await audit(page, 'the assistant while it answers');
            release();
            await expect(stop).toHaveCount(0);
            const desk = answers(panel, en).last();
            await expect(desk.getByRole('list', { name: 'Posts', exact: true }).getByRole('listitem').first()).toBeVisible();
            await audit(page, 'an answer with a screen');
            const step = desk.getByRole('button', { name: en['assistant.did.showed'], exact: true });
            await step.click();
            await expect(desk.getByText(en['assistant.step.sent'], { exact: true })).toBeVisible();
            await audit(page, 'a step, open');
            await step.click();

            const publish = await ask(panel, en, 'Publish the ready ones');
            const card = publish.getByRole('region', { name: en['assistant.proposal.heading'], exact: true });
            await audit(page, 'a proposal that waits');
            await card.getByRole('button', { name: en['assistant.proposal.decline'], exact: true }).click();
            await expect(card).toHaveCount(0);
            await expect(publish).toContainText(fill(en['assistant.proposal.declined'], { proposal: '' }).trim());
            await expect(stop).toHaveCount(0);
            await audit(page, 'a declined proposal');

            const approval = await ask(panel, en, APPROVE);
            await approval
                .getByRole('region', { name: en['assistant.proposal.heading'], exact: true })
                .getByRole('button', { name: en['assistant.proposal.approve'], exact: true })
                .click();
            await expect(approval).toContainText(closingPattern(APPROVE, 'en'));
            await audit(page, 'an approved proposal');
            await approval.getByRole('button', { name: en['actions.undo.label'], exact: true }).click();
            await toast(page, en['actions.undo.undone']).waitFor();

            await page.goto('/admin/forge/screens');
            await page.getByRole('link', { name: 'Publishing this quarter', exact: true }).first().click();
            await expect(page.getByRole('heading', { level: 1, name: 'Publishing this quarter' })).toBeVisible();
            await audit(page, 'a saved screen');
        });

        test('axe finds no violation in the assistant on a phone', async ({ browser }) => {
            const context = await browser.newContext({
                colorScheme,
                viewport: { width: 390, height: 844 },
                isMobile: true,
                hasTouch: true,
            });
            const page = await context.newPage();
            await signIn(page, 'admin');
            await page.goto('/admin/forge');
            const panel = await openAssistant(page, en, 'dialog');
            await audit(page, 'the assistant on a phone');
            await ask(panel, en, 'What waits for a review?');
            await audit(page, 'an answer on a phone');
            await context.close();
        });

        test("axe finds no violation in a phone's Display sheet", async ({ browser }) => {
            const context = await browser.newContext({
                colorScheme,
                viewport: { width: 390, height: 844 },
                isMobile: true,
                hasTouch: true,
            });
            const page = await context.newPage();
            await signIn(page, 'admin');
            await page.goto('/admin/forge/comments');
            await page.getByRole('button', { name: 'Display', exact: true }).click();
            await page.getByRole('dialog').getByRole('combobox', { name: 'Sort by', exact: true }).waitFor();
            await audit(page, "a phone's Display sheet");
            await context.close();
        });
    });
}

/**
 * The controls whose look identifies them, apart from a text label: fields, selects, checkboxes, radios and switches.
 * A disabled control is exempt from WCAG 1.4.11, and a read-only one is text that the user reads.
 */
const enabled = (selectors: string[]) =>
    selectors
        .map(
            (selector) =>
                `${selector}:not(:disabled, [readonly], [aria-disabled="true"], [aria-readonly="true"], [data-disabled])`,
        )
        .join(', ');

/** The controls that nothing but their boundary shows while they are unchecked. */
const BOXES = ['[role="checkbox"]', '[role="radio"]', '[role="switch"]'];

const BOUNDED = [
    ...BOXES,
    'input:not([type="hidden"])',
    'select',
    'textarea',
    // A promoted filter opens from a toolbar's button, whose words name it.
    '[role="combobox"]:not([data-slot="button-group"] > *)',
];

/**
 * What falls under 3:1 against the colors around it (WCAG 1.4.11), each named with its ratio: with `focus`, the ring
 * of the element that has the focus, against what is behind it; otherwise every visible control's boundary, its border
 * or, where that is transparent, its fill (a switch's track, a checked box), or with neither its chevron, against what
 * is behind it. An input in an
 * input group, among a combobox's chips or among a date's or a time's segments is bounded by the group. Colors are read
 * through a canvas, which turns any CSS color into sRGB.
 */
function faintIndicators(page: Page, selectors: string[], focus = false) {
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
            // The input group, a combobox's chips or a time's segments around `element`, which draw its boundary.
            const inputGroup = (element: Element) => {
                for (
                    let node = element.parentElement, depth = 0;
                    node && depth < 2;
                    node = node.parentElement, depth++
                ) {
                    const frame =
                        node.matches(':is([role="group"], [role="toolbar"]):not([aria-label], [aria-labelledby])') ||
                        node.matches('[data-slot="input-group"]');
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
                    // A link stretched over its card rings the card, by its `::after`.
                    const stretched = getComputedStyle(node, '::after');
                    if (stretched.content !== 'none' && stretched.boxShadow !== 'none')
                        return /(?:rgba?|okl(?:ab|ch))\([^)]+\)(?= 0px 0px 0px [1-9])/.exec(stretched.boxShadow)?.[0];
                    // A transparent outline is for forced colours, beside the ring that shows without them.
                    if (
                        style.outlineStyle !== 'none' &&
                        Number.parseFloat(style.outlineWidth) > 0 &&
                        rgba(style.outlineColor)[3] > 0
                    )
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
                for (let depth = 0; ringed && depth < 6 && !ring; depth++) {
                    ring = ringOf(ringed);
                    if (!ring) ringed = ringed.parentElement;
                }
                if (!ring || !ringed) return [`${name(element)} shows no focus`];
                const back = behind(ringed);
                // A ring at half strength may surround a boundary that takes the ring's colour in full.
                const style = getComputedStyle(ringed);
                const border = rgba(style.borderTopColor);
                const takesRing =
                    Number.parseFloat(style.borderTopWidth) > 0 &&
                    String(border) === String(rgba(style.getPropertyValue('--ring')));
                const value = ratio(over(takesRing ? border : rgba(ring), back), back);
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
                    const fill = rgba(style.backgroundColor);
                    const chevron = box.querySelector('svg');
                    const edge =
                        Number.parseFloat(style.borderTopWidth) > 0 && border[3] > 0
                            ? border
                            : fill[3] === 0 && chevron
                              ? rgba(getComputedStyle(chevron).color)
                              : fill;
                    const value = ratio(over(edge, back), back);
                    return value >= 2.995 ? [] : [`${name(element)}'s boundary ${value.toFixed(2)}:1`];
                });
        },
        [enabled(selectors), focus] as const,
    );
}

/** Tabs through up to `stops` stops of the view, and returns every focus ring under 3:1 on the way. */
async function faintFocusRings(page: Page, stops = 40) {
    const faint = new Set<string>();
    await page.evaluate(() => document.body.focus());
    for (let stop = 0; stop < stops; stop++) {
        await page.keyboard.press('Tab');
        for (const finding of await faintIndicators(page, BOUNDED, true)) faint.add(finding);
    }
    return [...faint];
}

// The views that hold every kind of control, each handed to `check`.
async function walkControls(page: Page, check: (view: string) => Promise<void>) {
    await page.goto('/admin/forge');
    await check('the dashboard');
    await page.goto('/admin/forge/posts');
    const posts = records(page.getByRole('table', { name: 'Posts', exact: true }));
    await posts.first().waitFor();
    await check("the posts' list");
    const draft = posts.filter({ has: page.getByText('Draft', { exact: true }) }).first();
    await draft.getByRole('button', { name: 'Open actions' }).click();
    await page.getByRole('menu').waitFor();
    await check("a row's actions menu");
    await page.keyboard.press('Escape');
    await page.getByRole('menu').waitFor({ state: 'detached' });
    await runRowAction(draft, 'Publish');
    // The time's control loads after its dialog opens.
    await page.getByRole('dialog').getByRole('spinbutton').first().waitFor();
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

        test("unchecked controls' boundaries and focus rings stand out at 3:1", async ({ page }) => {
            await signIn(page, 'admin');
            await walkControls(page, async (view) => {
                expect.soft(await faintIndicators(page, BOXES), `every box's boundary on ${view} is 3:1`).toEqual([]);
                // Tabbing on would close a popup, whose items show focus as a fill rather than a ring.
                if (/menu|options/.test(view)) return;
                expect.soft(await faintFocusRings(page), `every focus ring on ${view} is 3:1`).toEqual([]);
            });
        });

        test('every boundary stands out at 3:1 for a user who asks for more contrast', async ({ page }) => {
            await page.emulateMedia({ contrast: 'more' });
            await signIn(page, 'admin');
            await walkControls(page, async (view) => {
                expect.soft(await faintIndicators(page, BOUNDED), `every boundary on ${view} is 3:1`).toEqual([]);
            });
        });
    });
}

test("a value's tooltip is a 24 px target", async ({ page }) => {
    // The target that a press meets, probed a pixel at a time from its middle, so a neighbour's hit area counts.
    const pressable = (locator: Locator) =>
        locator.evaluate((element) => {
            element.scrollIntoView({ block: 'center' });
            const box = element.getBoundingClientRect();
            const [x, y] = [box.left + box.width / 2, box.top + box.height / 2];
            const meets = (dx: number, dy: number) => element.contains(document.elementFromPoint(x + dx, y + dy));
            const reach = (dx: number, dy: number) => {
                let n = 0;
                while (n < 30 && meets(dx * (n + 1), dy * (n + 1))) n++;
                return n;
            };
            return { width: reach(-1, 0) + reach(1, 0) + 1, height: reach(0, -1) + reach(0, 1) + 1 };
        });
    await page.setViewportSize({ width: 390, height: 844 });
    await signIn(page, 'admin');
    // A comment's card, whose lines sit close, and a post's View page.
    for (const path of ['/admin/forge/comments?tab=pending', '/admin/forge/posts/1']) {
        await page.goto(path);
        const trigger = page.getByRole('main').getByRole('button').filter({ has: page.getByRole('time') }).first();
        await expect(trigger).toBeVisible();
        // The probe steps a pixel from the middle, so a target can read a pixel short.
        const target = await pressable(trigger);
        expect.soft(target.width, `the trigger on ${path} is 24 px wide`).toBeGreaterThanOrEqual(23);
        expect.soft(target.height, `the trigger on ${path} is 24 px high`).toBeGreaterThanOrEqual(23);
    }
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
                ].map(Number.parseFloat),
                zoom: style.getPropertyValue('--tw-enter-scale'),
                transition: style.transitionProperty,
                durations: element.getAnimations().map((animation) => animation.effect!.getComputedTiming().duration),
            };
        });

    test('dialogs, menus and sheets neither slide nor zoom', async ({ page }) => {
        await signIn(page, 'admin');
        await page.goto('/admin/forge/posts');
        const posts = records(page.getByRole('table', { name: 'Posts', exact: true }));
        await posts.first().waitFor();
        const draft = posts.filter({ has: page.getByText('Draft', { exact: true }) }).first();
        await draft.getByRole('button', { name: 'Open actions' }).click();
        const menu = await motion(page.getByRole('menu'));
        expect(menu.slide, 'the menu does not slide').toEqual([0, 0]);
        expect(menu.zoom, 'the menu does not zoom').toBe('1');
        expect(Math.max(0, ...menu.durations.map(Number)), 'the menu fades within 100 ms').toBeLessThanOrEqual(100);
        await page.getByRole('menuitem', { name: 'Delete' }).click();
        const dialog = await motion(page.getByRole('alertdialog'));
        expect(dialog.slide, 'the dialog does not slide').toEqual([0, 0]);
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
            await chart.getByRole('application').or(chart.getByRole('img')).waitFor();
        }
        // What is still loading pulses its skeletons, a widget's and an editable column's among them.
        await expect
            .poll(
                () =>
                    // A scroller's faded edge follows its scroll, not the clock.
                    page.evaluate(
                        () =>
                            document
                                .getAnimations()
                                .filter(
                                    (animation) =>
                                        animation.timeline === document.timeline && animation.playState === 'running',
                                ).length,
                    ),
                { message: 'nothing moves on the dashboard' },
            )
            .toBe(0);
    });
});
