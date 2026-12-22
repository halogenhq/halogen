// The authorization-server scenarios of the MCP conformance suite against the newsroom's OAuth server (P54 T54.5): its
// metadata, and the authorization code grant with PKCE. The suite prints the address that a person opens to finish the
// grant, so Linh Tran, the seeded admin, allows the client there. It registers one client under the run's name and
// leaves its consent behind, which no other scenario reads.
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { fileURLToPath } from 'node:url';

import { expect, signIn, test } from './support';

const SUITE = fileURLToPath(import.meta.resolve('@modelcontextprotocol/conformance/dist/index.js'));
/** Where the suite waits for the grant's answer. */
const PORT = '3998';

test('The Forge passes the MCP authorization-server scenarios', async ({ page, baseURL, errors, run }, info) => {
    // Allow leaves the panel for the client through Inertia's external redirect, a 409 with the location.
    errors.allow(/status of 409/);
    await signIn(page, 'admin');
    const registered = await page.request.post('/admin/oauth/register', {
        data: { client_name: `MCP conformance ${run}`, redirect_uris: [`http://127.0.0.1:${PORT}/callback`] },
    });
    expect(registered.status()).toBe(201);
    const { client_id: clientId } = (await registered.json()) as { client_id: string };

    const suite = spawn(process.execPath, [
        SUITE,
        'authorization',
        ...['--url', `${baseURL}/admin`, '--resource', `${baseURL}/admin/mcp`, '--client-id', clientId],
        ...['--port', PORT, '--spec-version', '2026-07-28'],
    ]);
    const closed = once(suite, 'close');
    let output = '';
    for (const stream of [suite.stdout, suite.stderr]) stream.on('data', (chunk) => (output += chunk));
    try {
        const address = () => /^http\S+\/oauth\/authorize\?\S+$/m.exec(output)?.[0] ?? '';
        await expect.poll(address, 'the suite asks for the grant').not.toBe('');
        await page.goto(address());
        await page.getByRole('button', { name: 'Allow', exact: true }).click();

        const [status] = await closed;
        // A scenario that the suite skips leaves the status at 0 and passes no check.
        for (const scenario of ['authorization-server-metadata-endpoint', 'authorization-code-grant']) {
            expect(output).toMatch(new RegExp(`✓ ${scenario}: [1-9]\\d* passed, 0 failed`));
        }
        expect(status).toBe(0);
    } finally {
        suite.kill();
        await info.attach('conformance', { body: output });
    }
});
