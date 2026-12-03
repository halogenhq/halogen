// E2E for field behaviour: a category's slug follows its name until the user edits the slug, on the create page
// and on the edit page, and the Post form shows its canonical URL disabled, with a hint, and never submits it.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/field-behaviour.mjs
//
// See `support.mjs` for the browser. It creates two categories named for the run, and saves a seeded syndicated
// post unchanged.
import { base, check, checkNoErrors, launch, logIn, run, watch } from './support.mjs';

const browser = await launch();
const errors = [];
const page = watch(await browser.newPage(), errors);

const name = () => page.getByLabel('Name', { exact: true });
const slug = () => page.getByLabel('Slug', { exact: true });

try {
    await logIn(page);

    // The slug follows the name as the user types it, until the user edits the slug.
    await page.goto(`${base}/admin/categories/create`);
    await name().pressSequentially(`Rust News ${run}`);
    check((await slug().inputValue()) === `rust-news-${run}`, 'the slug follows the name');
    check(
        (await page.getByText('Follows the name until you edit it').count()) === 1,
        "the slug's hint shows beside its label",
    );
    await slug().fill(`rust-${run}`);
    await name().pressSequentially(' Weekly');
    check((await slug().inputValue()) === `rust-${run}`, 'an edited slug no longer follows the name');
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(`${base}/admin/categories/rust-${run}/edit`);
    check(true, 'the category saves with the edited slug');

    // On the edit page, a slug that isn't the name's starts edited, and one that is follows it.
    await name().fill(`Renamed ${run}`);
    check((await slug().inputValue()) === `rust-${run}`, "a stored slug that isn't the name's stays");
    await page.goto(`${base}/admin/categories/create`);
    await name().fill(`Go ${run}`);
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(`${base}/admin/categories/go-${run}/edit`);
    await name().fill(`Go Weekly ${run}`);
    check((await slug().inputValue()) === `go-weekly-${run}`, "a stored slug that is the name's follows it");

    // A disabled field shows its hint, and the form never submits it: a syndicated post's canonical URL, which
    // only the posts import sets, in the collapsed "Search engines" section.
    await page.goto(`${base}/admin/posts?search=accessible-forms-in-practice`);
    const edit = await page.locator('tbody a[href$="/edit"]').first().getAttribute('href');
    await page.goto(`${base}${edit}`);
    await page.getByRole('button', { name: 'Search engines' }).click();
    const canonical = page.getByLabel('Canonical URL', { exact: true });
    await canonical.waitFor();
    check(await canonical.isDisabled(), 'the canonical URL is disabled');
    check(
        (await canonical.inputValue()) === 'https://blog.example.org/accessible-forms-in-practice',
        'it shows where the post first ran',
    );
    check((await page.getByText('Set on import').count()) === 1, 'its hint shows beside its label');
    check(
        (await canonical.getAttribute('aria-describedby'))?.includes('canonical_url-hint'),
        'its hint describes it',
    );
    const save = page.waitForRequest((request) => request.method() === 'PATCH');
    await page.getByRole('button', { name: 'Save changes', exact: true }).click();
    const body = JSON.parse((await save).postData() ?? '{}');
    check(!('canonical_url' in body) && 'title' in body, 'a disabled field submits nothing');
    await page.getByText('Saved.').waitFor();

    checkNoErrors(errors);
} finally {
    await browser.close();
}
