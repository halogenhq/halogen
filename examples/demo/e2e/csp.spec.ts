// The panel's strict script CSP (D30): a nonce of its own on every response, which the page's scripts carry, and no
// `'unsafe-eval'`. The panel runs with no violation through the pages that load the most: the dashboard's charts, the
// lists with their widgets, the post's rich editor, a comment's Markdown preview, the asset module's Calendar and the
// venue's map, the Issue wizard, Settings, a toast and dark mode. A script that the page didn't nonce is refused and
// reported. It creates a category under the run's name.
import type { BrowserContext, Page } from '@playwright/test';

import { expect, logIn, test } from './support';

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
        expect.stringMatching(/^'nonce-[A-Za-z0-9]{32}'$/),
        "'strict-dynamic'",
    ]);
    expect(policy, 'no script is evaluated from a string').not.toContain('unsafe-eval');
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

test('the panel runs with no violation', async ({ page, context, run }) => {
    const reported = await violations(context);
    await logIn(page);
    await page.waitForLoadState('networkidle');
    for (const path of [
        '/admin/posts',
        '/admin/posts/create',
        '/admin/comments/1/edit',
        '/admin/subscribers',
        '/admin/issues/create',
        '/admin/staff',
        '/admin/settings',
        '/admin/calendar',
    ]) {
        await visit(page, path);
    }

    // The rich editor, which loads with its own chunk, takes text.
    await visit(page, '/admin/posts/create');
    await page.locator('[contenteditable=true]').first().click();
    await page.keyboard.type('Strict');
    // A comment's Markdown preview renders its HTML.
    await visit(page, '/admin/comments/1/edit');
    await page.getByRole('tab', { name: 'Preview' }).click();
    // A venue's View page, whose map entry is the asset module's component.
    await visit(page, '/admin/venues');
    await page.locator('tbody tr a').first().click();
    await page.waitForLoadState('networkidle');
    // A save's toast, which loads sonner with the first toast.
    await visit(page, '/admin/categories/create');
    await page.getByLabel('Name').fill(`CSP ${run}`);
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await expect(page.getByText('Created.')).toBeVisible();
    // The dashboard in dark mode, from the cookie.
    await context.addCookies([{ name: 'appearance', value: 'dark', url: page.url() }]);
    await visit(page, '/admin');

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
