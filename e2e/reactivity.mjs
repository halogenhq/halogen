// E2E for field conditions on the Post form: `published_at` shows only while `published` is
// on, toggling it sends no request, a hidden field submits nothing, the form store submits JSON values, and a
// server error keeps the user's input and is linked to its field.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/reactivity.mjs
//
// See `support.mjs` for the browser. It creates a draft and a published post, named for the run.
import { base, check, checkNoErrors, launch, logIn, run, watch } from './support.mjs';

const browser = await launch();
const errors = [];
const page = watch(await browser.newPage(), errors);
const viteRequests = [];
let requests = null;
page.on('request', (request) => {
    if (/:517\d\//.test(request.url())) viteRequests.push(request.url());
    requests?.push(`${request.method()} ${request.url()}`);
});

// The form's only switch: the Toggle for `published`, in the Publishing section.
const published = () => page.locator('form').getByRole('switch');
const publishedAt = () => page.getByLabel('Published at', { exact: true });

/** Opens the create page, whose author starts as the writer, and fills in the title. */
async function startPost(title) {
    await page.goto(`${base}/admin/posts/create`);
    await page.getByLabel('Title', { exact: true }).waitFor();
    check(
        (await page.getByRole('combobox', { name: 'Author' }).inputValue()) === 'Linh Tran',
        'a new post starts with its writer as the author',
    );
    await page.getByLabel('Title', { exact: true }).fill(title);
}

/** Submits the form and returns the JSON it sent. */
async function send() {
    const request = page.waitForRequest(
        (request) => request.method() === 'POST' && new URL(request.url()).pathname === '/admin/posts',
    );
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    return JSON.parse((await request).postData() ?? '{}');
}

/** Creates the post and returns the JSON the form submitted. */
async function submit() {
    const body = await send();
    await page.getByText('Created.').waitFor();
    return body;
}

try {
    await logIn(page);

    // Toggling shows and hides the field in the browser alone.
    await startPost(`Reactive draft ${run}`);
    check(!(await publishedAt().isVisible()), 'published_at is hidden while published is off');
    requests = [];
    await published().click();
    await publishedAt().waitFor({ state: 'visible' });
    check(true, 'switching published on shows published_at');
    await published().click();
    await publishedAt().waitFor({ state: 'hidden' });
    check(true, 'switching published off hides it again');
    await published().click();
    await publishedAt().waitFor({ state: 'visible' });
    await page.waitForTimeout(300);
    check(requests.length === 0, `toggling sends no request${requests.length ? `: ${requests.join(', ')}` : ''}`);
    requests = null;

    // A field hidden after it was filled submits nothing.
    await publishedAt().fill('2026-12-02T10:30');
    await published().click();
    await publishedAt().waitFor({ state: 'hidden' });
    const draft = await submit();
    check(draft.published === false && !('published_at' in draft), 'a hidden published_at submits nothing');
    check(
        draft.stage === 'draft' &&
            Array.isArray(draft.tags) &&
            draft.featured === false &&
            draft.visibility === 'public' &&
            draft.comments_enabled === true &&
            draft.reading_time === null &&
            !('created_at' in draft) &&
            !('word_count' in draft),
        `the store submits each field's JSON value: ${JSON.stringify(draft)}`,
    );

    // A server error keeps what the user entered, and is linked to its field.
    await startPost('');
    await page.getByLabel('Reading time', { exact: true }).fill('5');
    await page.getByLabel('Title', { exact: true }).evaluate((input) => input.removeAttribute('required'));
    const rejected = await send();
    check(rejected.reading_time === 5, 'a number input submits a JSON number');
    const title = page.getByLabel('Title', { exact: true });
    await page.locator('#title-error').waitFor();
    check((await title.getAttribute('aria-describedby')) === 'title-error', "the title's error describes it");
    check(
        (await page.getByLabel('Reading time', { exact: true }).inputValue()) === '5',
        'the form keeps its values after a server error',
    );

    // A shown field submits its value.
    await startPost(`Reactive post ${run}`);
    await published().click();
    await publishedAt().fill('2026-12-02T10:30');
    const live = await submit();
    check(
        live.published === true && typeof live.published_at === 'string' && live.published_at.endsWith('Z'),
        `a shown published_at submits its instant: ${live.published_at}`,
    );

    check(viteRequests.length === 0, 'no requests go to a Vite dev server');
    checkNoErrors(errors);
} finally {
    await browser.close();
}
