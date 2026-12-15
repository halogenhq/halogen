// The consent page of the newsroom's OAuth server (P54 T54.5): Linh Tran, the seeded admin, connects an MCP client that
// registers itself under the run's name. The consent lists Read, Write and Delete on Posts, she unticks Delete, and the
// browser goes back to the client's local helper with a code and the server's issuer. The page passes axe, can't be
// framed, and refuses an answer without the session's CSRF token. It registers one client under the run's name and
// leaves its consent behind, which no other scenario reads.
import { audit, expect, openDashboard, signIn, test } from './support';

/** The local helper of the MCP host, which the scenario answers itself rather than letting the browser leave. */
const CALLBACK = 'http://127.0.0.1:3999/callback';
/** RFC 7636's example challenge (appendix B). */
const CHALLENGE = 'E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM';

test('Linh connects Claude to The Forge without Delete', async ({ browser, baseURL, errors, run }) => {
    // Allow leaves the panel for the client's helper through Inertia's external redirect, a 409 with the location,
    // which the browser logs.
    errors.allow(/status of 409/);
    const context = await browser.newContext();
    const page = await context.newPage();
    const registered = await context.request.post('/admin/oauth/register', {
        data: { client_name: `Claude ${run}`, redirect_uris: [CALLBACK] },
    });
    expect(registered.status()).toBe(201);
    const { client_id: clientId } = (await registered.json()) as { client_id: string };
    await page.route(`${CALLBACK}**`, (route) => route.fulfill({ body: 'Connected.' }));
    await signIn(page, 'admin');
    await openDashboard(page);

    const authorize = `/admin/oauth/authorize?${new URLSearchParams({
        response_type: 'code',
        client_id: clientId,
        redirect_uri: CALLBACK,
        code_challenge: CHALLENGE,
        code_challenge_method: 'S256',
        state: run,
        resource: `${baseURL}/admin/mcp`,
        scope: 'read:posts write:posts delete:posts',
    })}`;
    const response = await page.goto(authorize);
    const headers = await response!.allHeaders();
    expect(headers['x-frame-options'], 'no site frames the page').toBe('DENY');
    expect(headers['content-security-policy']).toContain("frame-ancestors 'none'");

    await expect(page.getByRole('heading', { name: `Connect Claude ${run} to your account` })).toBeVisible();
    await expect(page.getByText(`Afterwards you go back to ${CALLBACK}.`)).toBeVisible();
    const scopes = page.getByRole('group', { name: 'Let it' });
    await expect(scopes.getByRole('checkbox')).toHaveCount(3);
    await audit(page, 'the consent page');

    // A forged answer from another page carries no CSRF token, and issues nothing.
    const forged = await context.request.post('/admin/oauth/authorize', {
        data: { request: 'forged', allow: true, scopes: ['read'] },
        maxRedirects: 0,
    });
    expect(forged.status(), "the answer needs the session's CSRF token").toBe(403);
    expect(forged.headers()['x-csrf-error']).toBe('token-mismatch');

    await scopes.getByRole('checkbox', { name: 'Delete records' }).uncheck();
    await page.getByRole('button', { name: 'Allow' }).click();
    await page.waitForURL((url) => url.href.startsWith(CALLBACK));
    const answer = new URL(page.url());
    expect(answer.searchParams.get('code')).toMatch(/^[A-Za-z0-9]{64}$/);
    expect(answer.searchParams.get('state')).toBe(run);
    expect(answer.searchParams.get('iss')).toBe(`${baseURL}/admin`);
    await context.close();
});
