// The panel's strict CSP (D30, P46 T46.6): a nonce of its own on every response, which the page's scripts and style
// elements carry, no `'unsafe-eval'`, no `'unsafe-inline'` but on `style` attributes, and reports to the panel. The panel
// runs with no violation through every kind of page: the login and password reset, the dashboard's charts, the lists
// with their widgets, a post's View page and rich editor, a comment's Markdown preview, the meetups' calendar and
// the venue's map, the Redirects plugin's two lists, the Headline notice plugin's banner, a custom element of its module, the
// Issue wizard, Settings, a 404 and a viewer's 403 inside the layout, the bell's drawer, an action's modal, the import
// dialog, the collapsed sidebar's menus, a toast and dark mode.
// A script that the page didn't nonce is refused and reported, and the script that a seeded article keeps never reaches
// its View page. It creates a category under the run's name.
import type { BrowserContext, Page } from '@playwright/test';

import {
    cards,
    expect,
    navigation,
    openDashboard,
    records,
    runRowAction,
    SANDBOXED_FRAME,
    signIn,
    test,
    toast,
} from './support';

type Violation = { directive: string; blocked: string; source: string; page: string };

/** Collects the CSP violations that every page of `context` reports from now on. */
async function violations(context: BrowserContext) {
    const reported: Violation[] = [];
    await context.exposeBinding('reportCspViolation', (_source, violation: Violation) => reported.push(violation));
    await context.addInitScript(() =>
        document.addEventListener('securitypolicyviolation', (event) =>
            // @ts-expect-error The binding that `exposeBinding` adds.
            window.reportCspViolation({
                directive: event.effectiveDirective,
                blocked: event.blockedURI,
                source: `${event.sourceFile}:${event.lineNumber}`,
                page: location.pathname,
            }),
        ),
    );
    return reported;
}

/** Visits `path` and waits for what it loads after it shows, such as its widgets and lazy chunks. */
async function visit(page: Page, path: string) {
    await page.goto(path);
    await page.waitForLoadState('networkidle');
}

/** The policy's directives by name. */
function directives(policy: string) {
    return new Map(
        policy.split(';').map((directive) => {
            const [name, ...sources] = directive.trim().split(/\s+/);
            return [name, sources] as const;
        }),
    );
}

test('every response carries a strict script policy with a nonce of its own', async ({ page, request }) => {
    const first = await request.get('/admin/login');
    const second = await request.get('/admin/login');
    const [policy, other] = [first, second].map((response) => response.headers()['content-security-policy'] ?? '');
    const scripts = directives(policy).get('script-src') ?? [];
    expect(scripts, 'scripts run with the nonce and what they load').toEqual([
        // A base64 value of CSP's grammar, long enough for 128 random bits.
        expect.stringMatching(/^'nonce-[A-Za-z0-9+/_-]{22,}={0,2}'$/),
        "'strict-dynamic'",
    ]);
    expect(policy, 'no script is evaluated from a string').not.toContain('unsafe-eval');
    expect(directives(policy).get('style-src-elem'), 'style elements need the nonce').toEqual([
        "'self'",
        scripts[0],
    ]);
    expect(directives(policy).get('style-src-attr'), 'only style attributes stay inline').toEqual(["'unsafe-inline'"]);
    expect(directives(policy).get('report-to')).toEqual(['halogen-csp']);
    expect(first.headers()['reporting-endpoints']).toMatch(/^halogen-csp=".*\/admin\/csp-reports"$/);
    expect(directives(policy).get('object-src')).toEqual(["'none'"]);
    expect(directives(policy).get('base-uri')).toEqual(["'none'"]);
    expect(directives(other).get('script-src')?.[0], 'each response has a fresh nonce').not.toEqual(scripts[0]);

    // The page's module script, and the nonce that Vite's preloads read, carry the response's nonce.
    const response = await page.goto('/admin/login');
    const nonce = /'nonce-([^']+)'/.exec((await response!.allHeaders())['content-security-policy'] ?? '')?.[1];
    const carried = await page.evaluate(() => ({
        script: document.querySelector<HTMLScriptElement>('script[type=module]')?.nonce,
        meta: document.querySelector<HTMLMetaElement>('meta[property=csp-nonce]')?.nonce,
    }));
    expect(carried).toEqual({ script: nonce, meta: nonce });
});

test('the panel runs with no violation', async ({ browser, page, context, run, errors }) => {
    const reported = await violations(context);
    for (const path of ['/admin/login', '/admin/forgot-password']) await visit(page, path);
    await signIn(page, 'admin');
    await openDashboard(page);
    await page.waitForLoadState('networkidle');
    for (const path of [
        '/admin/forge/posts',
        '/admin/forge/posts/create',
        '/admin/forge/comments/1/edit',
        '/admin/forge/subscribers',
        '/admin/forge/issues/create',
        '/admin/forge/staff',
        '/admin/forge/website/settings',
        '/admin/forge/meetups',
        '/admin/forge/meetups?layout=calendar',
        '/admin/forge/website/redirects',
        '/admin/forge/website/missing-pages',
    ]) {
        await visit(page, path);
    }
    errors.allow(SANDBOXED_FRAME);
    await visit(page, '/admin/forge/confirm-subscription/en/edit');
    await expect(page.frameLocator('email-texts-preview iframe').locator('script')).toHaveCount(0);
    // The Headline notice plugin's banner on a post's edit page, which its module defines as a custom element and loads like
    // any asset module.
    await visit(page, '/admin/forge/posts/1/edit');
    await expect(page.getByText('Renamed posts keep their old /read/ links.')).toBeVisible();

    // A post's View page, and the error page of a post that isn't there, inside the layout.
    const posts = (page: Page) => records(page.getByRole('table', { name: 'Posts', exact: true }));
    await visit(page, '/admin/forge/posts');
    await posts(page).first().getByRole('link').first().click();
    await page.waitForLoadState('networkidle');
    errors.allow(/404/);
    await visit(page, '/admin/forge/posts/999999999');
    // The bell's drawer, an action's modal, the import dialog and the collapsed sidebar's menus.
    await visit(page, '/admin/forge/posts');
    await page.getByRole('button', { name: /^Notifications/ }).click();
    await page.keyboard.press('Escape');
    await page.getByRole('button', { name: 'Import', exact: true }).click();
    await expect(page.getByRole('dialog', { name: 'Import Posts' })).toBeVisible();
    await page.keyboard.press('Escape');
    await runRowAction(posts(page).filter({ has: page.getByText('Draft', { exact: true }) }).first(), 'Publish');
    await expect(page.getByRole('dialog', { name: 'Publish' })).toBeVisible();
    await page.keyboard.press('Escape');
    const toggle = page.getByRole('main').getByRole('button', { name: 'Toggle sidebar' });
    await toggle.click();
    await navigation(page).getByRole('button', { name: 'Newsroom', exact: true }).click();
    await expect(page.getByRole('menuitem', { name: 'Posts', exact: true })).toBeVisible();
    await page.keyboard.press('Escape');
    await toggle.click();

    // A viewer's 403, inside the layout.
    const viewer = await browser.newContext();
    const reportedToViewer = await violations(viewer);
    const viewing = await viewer.newPage();
    await signIn(viewing, 'viewer');
    await visit(viewing, '/admin/forge/posts');
    const view = await posts(viewing).first().getByRole('link').first().getAttribute('href');
    errors.allow(/403/);
    await visit(viewing, `${new URL(view!, viewing.url()).pathname}/edit`);
    await viewer.close();
    expect(reportedToViewer, "a viewer's pages report no CSP violation").toEqual([]);

    // The rich editor, which loads with its own chunk, takes text.
    await visit(page, '/admin/forge/posts/create');
    await page.getByRole('textbox', { name: 'Content' }).click();
    await page.keyboard.type('Strict');
    // A comment's Markdown preview renders its HTML.
    await visit(page, '/admin/forge/comments/1/edit');
    await page.getByRole('tab', { name: 'Preview' }).click();
    // A venue's View page, whose map entry is the asset module's component.
    await visit(page, '/admin/forge/venues');
    await cards(page, 'Venues')
        .first()
        .getByRole('link')
        .first()
        .click();
    await page.waitForLoadState('networkidle');
    // A save's toast, which loads the toast manager and the `Toaster` with the first toast.
    await visit(page, '/admin/forge/categories?create=1');
    await page.getByLabel('Name').fill(`CSP ${run}`);
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await expect(toast(page, 'Category created')).toBeVisible();
    // The dashboard in dark mode, from the cookie.
    await context.addCookies([{ name: 'appearance', value: 'dark', url: page.url() }]);
    await visit(page, '/admin/forge');

    expect(reported, 'the panel reports no CSP violation').toEqual([]);
});

test('a script that the page did not nonce is refused and reported', async ({ page, context, errors }) => {
    const reported = await violations(context);
    errors.allow(/Content Security Policy/);
    await visit(page, '/admin/login');

    const ran = await page.evaluate(() => {
        const element = document.createElement('div');
        element.setAttribute('onclick', 'window.injected = true');
        document.body.append(element);
        element.click();
        return (window as { injected?: boolean }).injected ?? false;
    });

    expect(ran, 'the inline handler never runs').toBe(false);
    await expect.poll(() => reported.map((violation) => violation.directive)).toContain('script-src-attr');
});

test("an article's script never runs on its View page", async ({ page, context }) => {
    const reported = await violations(context);
    await signIn(page, 'admin');
    // The seed's "A field guide to query planning" keeps the script that its partner's copy came with.
    await visit(page, '/admin/forge/posts?search=a-field-guide-to-query-planning');
    const href = await records(page.getByRole('table', { name: 'Posts', exact: true }))
        .first()
        .getByRole('link')
        .first()
        .getAttribute('href');
    await visit(page, new URL(href!, page.url()).pathname.replace(/\/edit$/, ''));

    await expect(
        page.getByRole('heading', { name: 'Article', exact: true }),
        'the View page shows the article',
    ).toBeVisible();
    await expect(page.getByRole('heading', { name: 'Where to start' }), 'with its markup').toBeVisible();
    const embedded = await page.evaluate(() => ({
        ran: (window as { planExplorer?: boolean }).planExplorer ?? false,
        scripts: document.querySelectorAll('main script').length,
    }));
    expect(embedded, 'the server took the script out of the article').toEqual({ ran: false, scripts: 0 });
    expect(reported, 'nothing on the page tried to run it').toEqual([]);
});
