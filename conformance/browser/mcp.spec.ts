// Minh Nguyen leaves a post in review without a reviewer and creates a token with Read and Actions on his profile.
// His MCP client finds the post in Needs review and publishes it once Minh confirms. The post and token are named
// for the run, and Minh revokes the token at the end.
import type { APIRequestContext } from '@playwright/test';

import { catalog } from './backend';
import { appCode, expect, logInThroughForm, SECRETS, test } from './support';

const ENDPOINT = '/admin/forge/mcp';
const PROTOCOL = '2026-07-28';

/** Calls the tool `name` with `params` as a client that shows forms, with `token`. */
async function callTool(request: APIRequestContext, token: string, name: string, params: Record<string, unknown>) {
    const response = await request.post(ENDPOINT, {
        headers: {
            authorization: `Bearer ${token}`,
            accept: 'application/json, text/event-stream',
            'mcp-protocol-version': PROTOCOL,
            'mcp-method': 'tools/call',
            'mcp-name': name,
        },
        data: {
            jsonrpc: '2.0',
            id: Date.now(),
            method: 'tools/call',
            params: {
                name,
                ...params,
                _meta: {
                    'io.modelcontextprotocol/protocolVersion': PROTOCOL,
                    'io.modelcontextprotocol/clientCapabilities': { elicitation: { form: {} } },
                },
            },
        },
    });
    expect(response.status()).toBe(200);
    return (await response.json()).result;
}

test('an editor’s client publishes a post in review once he confirms it', async ({ browser, errors, request, run }) => {
    const context = await browser.newContext();
    const profile = await context.newPage();
    await logInThroughForm(profile, 'editor');

    // Every seeded post in review already has a reviewer.
    const title = `Review queue ${run}`;
    await profile.goto('/admin/forge/posts/create');
    await profile.getByLabel('Title', { exact: true }).fill(title);
    await profile.getByRole('button', { name: 'In review', exact: true }).click();
    await profile.getByRole('button', { name: catalog('vi')['resources.form.create'], exact: true }).click();
    await profile.waitForURL(/\/admin\/forge\/posts\/\d+\/edit(\?|$)/);

    await profile.goto('/admin/forge/profile');
    const name = `MCP client ${run}`;
    const section = profile.getByRole('region', { name: 'Truy cập AI' });
    const modal = profile.getByRole('dialog', { name: 'Mã mới' });
    await section.getByRole('button', { name: 'Mã mới' }).click();
    await modal.getByLabel('Tên').fill(name);
    const confirmation = profile.waitForResponse('**/admin/forge/access-tokens');
    await modal.getByRole('button', { name: 'Tạo mã' }).click();
    expect((await confirmation).status()).toBe(423);
    errors.allow(/status of 423 \(Locked\)/);
    await profile.waitForURL((url) => url.pathname === '/admin/confirm-password');
    await profile.getByLabel('Mã', { exact: true }).fill(await appCode(SECRETS['editor@example.com']));
    await profile.waitForURL((url) => url.pathname === '/admin/forge/profile');
    await modal.getByLabel('Tên').fill(name);
    await modal.getByRole('checkbox', { name: 'Thao tác' }).check();
    await modal.getByRole('button', { name: 'Tạo mã' }).click();
    const created = profile.getByRole('dialog', { name: 'Đã tạo mã' });
    const token = await created.getByLabel('Mã', { exact: true }).inputValue();
    await created.getByRole('button', { name: 'Xong' }).click();

    // The client lists the posts in review, and reads the first with its version.
    const listed = await callTool(request, token, 'list-records', {
        arguments: { resource: 'posts', read: 'needs_review', per_page: 5 },
    });
    expect(listed.isError ?? false).toBe(false);
    const [post] = listed.structuredContent.records;
    expect(post).toBeDefined();
    expect(post.title).toBe(title);
    const read = await callTool(request, token, 'get-record', { arguments: { resource: 'posts', key: post.key } });
    expect(read.isError ?? false).toBe(false);
    const args = { resource: 'posts', action: 'publish', keys: [post.key], version: read.structuredContent.version };

    // Publishing asks Minh first, in a form that names the post, and runs once he accepts.
    const asked = await callTool(request, token, 'run-action', { arguments: args });
    expect(asked.resultType).toBe('input_required');
    expect(asked.inputRequests.confirm.params.message).toContain(post.title);
    const published = await callTool(request, token, 'run-action', {
        arguments: args,
        inputResponses: { confirm: { action: 'accept', content: { confirm: true } } },
        requestState: asked.requestState,
    });
    expect(published.isError ?? false).toBe(false);
    expect(published.structuredContent.outcomes).toEqual([
        expect.objectContaining({ key: post.key, outcome: 'succeeded' }),
    ]);

    await section.getByRole('button', { name: `Thu hồi ${name}` }).click();
    await profile.getByRole('alertdialog').getByRole('button', { name: 'Thu hồi' }).click();
    await context.close();
});
