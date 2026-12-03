// E2E for dependent options on the Post form: the subcategory select loads the children of the chosen
// category from the field-options endpoint, once per change, drops a choice that a new category doesn't offer, submits
// its choice, and shows it by its label on the edit page.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, whose News section has the
// subsections Releases and Industry, and Tutorials has Databases and Web, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/dependent-options.mjs
//
// See `support.mjs` for the browser. It creates a draft named for the run.
import { base, check, checkNoErrors, launch, logIn, run, watch } from './support.mjs';

const browser = await launch();
const errors = [];
const page = watch(await browser.newPage(), errors);
const viteRequests = [];
// The parents that the subcategory's options were loaded for, in order.
const loads = [];
page.on('request', (request) => {
    const url = new URL(request.url());
    if (/:517\d$/.test(url.host)) viteRequests.push(request.url());
    if (url.pathname === '/admin/posts/fields/subcategory_id/options') loads.push(url.searchParams.get('parent'));
});
let answered = 0;
page.on('response', (response) => {
    if (new URL(response.url()).pathname === '/admin/posts/fields/subcategory_id/options') answered += 1;
});

const subcategory = () => page.getByRole('combobox', { name: 'Subcategory', exact: true });

/** Chooses the post's category from the relationship select. */
async function chooseCategory(name) {
    await page.getByRole('combobox', { name: 'Category', exact: true }).click();
    await page.getByRole('option', { name, exact: true }).click();
}

/** Waits until the subcategory's options have loaded `count` times in all, and checks that no other load follows. */
async function loaded(count) {
    for (let waited = 0; answered < count && waited < 5000; waited += 50) await page.waitForTimeout(50);
    await page.waitForTimeout(400);
    check(loads.length === count, `the options load once per change (${loads.length} of ${count})`);
}

try {
    await logIn(page);

    await page.goto(`${base}/admin/posts/create`);
    await page.getByLabel('Title', { exact: true }).waitFor();
    await page.getByRole('combobox', { name: 'Author' }).click();
    await page.getByRole('option', { name: 'Linh Tran', exact: true }).click();
    await page.getByLabel('Title', { exact: true }).fill(`Filed post ${run}`);
    await page.waitForTimeout(400);
    check(loads.length === 0, 'a subcategory without a category loads no options');

    await chooseCategory('News');
    await loaded(1);
    await subcategory().click();
    await page.getByRole('option', { name: 'Releases', exact: true }).click();
    check((await subcategory().textContent()).includes('Releases'), 'the subcategory offers the children of News');

    // Tutorials has other subsections, so the one chosen under News no longer stands.
    await chooseCategory('Tutorials');
    await loaded(2);
    check(!(await subcategory().textContent()).includes('Releases'), 'a new category drops a choice it does not offer');
    await subcategory().click();
    await page.getByRole('option', { name: 'Databases', exact: true }).waitFor();
    const offered = await page.getByRole('option').allInnerTexts();
    check(offered.join() === '—,Databases,Web', `the subcategory offers the children of Tutorials: ${offered}`);
    await page.keyboard.press('Escape');

    await chooseCategory('News');
    await loaded(3);
    await subcategory().click();
    await page.getByRole('option', { name: 'Industry', exact: true }).click();
    const request = page.waitForRequest(
        (request) => request.method() === 'POST' && new URL(request.url()).pathname === '/admin/posts',
    );
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    const body = JSON.parse((await request).postData() ?? '{}');
    check(
        body.category_id === loads[2] && typeof body.subcategory_id === 'string',
        `the form submits the category and its subcategory: ${body.category_id}, ${body.subcategory_id}`,
    );
    await page.getByText('Created.').waitFor();
    await page.waitForURL(/\/admin\/posts\/\d+\/edit$/);

    await page.waitForFunction(() => document.getElementById('subcategory_id')?.textContent?.includes('Industry'));
    check(loads.length === 4 && loads[3] === loads[2], 'the edit page loads the options of its category at once');
    check(true, 'the edit page shows the subcategory by its label');

    check(viteRequests.length === 0, 'no requests go to a Vite dev server');
    checkNoErrors(errors);
} finally {
    await browser.close();
}
