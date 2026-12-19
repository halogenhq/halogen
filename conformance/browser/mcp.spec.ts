// Minh Nguyen leaves two posts in review without a reviewer and creates a token with Read and Actions on his profile.
// The official SDK's client finds them in No reviewer with it. A client that shows forms publishes the first once
// Minh confirms there. One that opens links alone sends him to the panel for the second, which waits for his
// confirmation in Publish's modal. The posts and the token are named for the run, and revoking the token at the end
// shuts both out.
import {
    Client,
    StreamableHTTPClientTransport,
    UnauthorizedError,
    type ClientCapabilities,
    type ElicitRequest,
} from '@modelcontextprotocol/client';

import { catalog, columnName } from './backend';
import { appCode, expect, logInThroughForm, SECRETS, test, toast } from './support';

type Question = ElicitRequest['params'];

// Connects a client with `token` whose user accepts each question, which it adds to `questions`.
async function connect(
    server: URL,
    token: string,
    elicitation: ClientCapabilities['elicitation'],
    questions: Question[],
) {
    const client = new Client(
        { name: 'halogen-browser', version: '1.0.0' },
        { capabilities: { elicitation }, versionNegotiation: { mode: { pin: '2026-07-28' } } },
    );
    client.setRequestHandler('elicitation/create', ({ params }) => {
        questions.push(params);
        return params.mode === 'url' ? { action: 'accept' } : { action: 'accept', content: { confirm: true } };
    });
    await client.connect(new StreamableHTTPClientTransport(server, { authProvider: { token: async () => token } }));
    return client;
}

// Calls a tool that has to succeed.
async function call<T>(client: Client, name: string, args: Record<string, unknown>) {
    const result = await client.callTool({ name, arguments: args });
    expect(result.isError ?? false, JSON.stringify(result.content)).toBe(false);
    return result.structuredContent as T;
}

test('an editor’s clients publish posts in review once he confirms each', async ({ baseURL, browser, errors, run }) => {
    const context = await browser.newContext();
    const panel = await context.newPage();
    await logInThroughForm(panel, 'editor');

    // Every seeded post in review already has a reviewer.
    const titles = [`Review in a form ${run}`, `Review in the panel ${run}`];
    for (const title of titles) {
        await panel.goto('/admin/forge/posts/create');
        await panel.getByRole('textbox', { name: columnName('vi', 'title'), exact: true }).fill(title);
        await panel.getByRole('button', { name: 'In review', exact: true }).click();
        await panel.getByRole('button', { name: catalog('vi')['resources.form.create'], exact: true }).click();
        await panel.waitForURL(/\/admin\/forge\/posts\/\d+\/edit(\?|$)/);
    }

    await panel.goto('/admin/forge/profile');
    const name = `MCP client ${run}`;
    const section = panel.getByRole('region', { name: 'Truy cập AI' });
    const modal = panel.getByRole('dialog', { name: 'Mã mới' });
    await section.getByRole('button', { name: 'Mã mới' }).click();
    await modal.getByLabel('Tên').fill(name);
    const confirmation = panel.waitForResponse('**/admin/forge/access-tokens');
    await modal.getByRole('button', { name: 'Tạo mã' }).click();
    expect((await confirmation).status()).toBe(423);
    errors.allow(/status of 423 \(Locked\)/);
    await panel.waitForURL((url) => url.pathname === '/admin/confirm-password');
    await panel.getByLabel('Mã', { exact: true }).fill(await appCode(SECRETS['editor@example.com']));
    await panel.waitForURL((url) => url.pathname === '/admin/forge/profile');
    await modal.getByLabel('Tên').fill(name);
    await modal.getByRole('checkbox', { name: 'Thao tác' }).check();
    await modal.getByRole('button', { name: 'Tạo mã' }).click();
    const created = panel.getByRole('dialog', { name: 'Đã tạo mã' });
    const token = await created.getByLabel('Mã', { exact: true }).inputValue();
    await created.getByRole('button', { name: 'Xong' }).click();

    const server = new URL('/admin/forge/mcp', baseURL);
    const questions: Question[] = [];
    const forms = await connect(server, token, { form: {} }, questions);
    const links = await connect(server, token, { url: {} }, questions);

    // Once it has listed the tools, the SDK checks each answer against its tool's schema.
    const { tools } = await forms.listTools();
    expect(tools.map((tool) => tool.name)).toEqual(
        expect.arrayContaining(['list-records', 'get-record', 'run-action']),
    );
    const inReview = async () => {
        const list = { resource: 'posts', read: 'needs_review', search: run };
        const { records } = await call<{ records: { key: string; title: string }[] }>(forms, 'list-records', list);
        return new Map(records.map((post) => [post.title, post.key]));
    };
    const posts = await inReview();
    expect([...posts.keys()].sort()).toEqual(titles);
    const publish = async (title: string) => {
        const key = posts.get(title);
        const { version } = await call<{ version: unknown }>(forms, 'get-record', { resource: 'posts', key });
        return { resource: 'posts', action: 'publish', keys: [key], version };
    };

    // In a client that shows forms, the question names the post, and accepting it publishes the post.
    const [inForm, inPanel] = titles;
    const published = await call<{ outcomes: unknown[] }>(forms, 'run-action', await publish(inForm));
    expect(published.outcomes).toEqual([expect.objectContaining({ key: posts.get(inForm), outcome: 'succeeded' })]);
    expect(questions).toHaveLength(1);
    expect(questions[0].message).toContain(inForm);

    // In one that opens links alone, the post stays in review until Minh publishes it in the panel.
    const sent = await links.callTool({ name: 'run-action', arguments: await publish(inPanel) });
    expect(sent.isError).toBe(true);
    expect(sent.structuredContent).toMatchObject({ error: 'confirm_in_panel' });
    expect(questions).toHaveLength(2);
    const asked = questions[1];
    if (asked.mode !== 'url') throw new Error('A client that opens links alone was asked in a form.');
    await panel.goto(asked.url);
    const question = panel.getByRole('dialog', { name: 'Xuất bản' });
    await expect(question.getByText(`Độc giả sẽ thấy “${inPanel}” trên trang web.`)).toBeVisible();
    expect([...(await inReview()).keys()]).toEqual([inPanel]);
    await question.getByRole('button', { name: 'Xuất bản', exact: true }).click();
    await toast(panel, 'Đã xuất bản.', 'Thông báo').waitFor();
    expect((await inReview()).size).toBe(0);

    await panel.goto('/admin/forge/profile');
    await section.getByRole('button', { name: `Thu hồi ${name}` }).click();
    await panel.getByRole('alertdialog').getByRole('button', { name: 'Thu hồi' }).click();
    await toast(panel, 'Đã thu hồi mã', 'Thông báo').waitFor();
    for (const client of [forms, links]) {
        await expect(client.callTool({ name: 'describe-resources' })).rejects.toThrow(UnauthorizedError);
        await client.close();
    }
    await context.close();
});
