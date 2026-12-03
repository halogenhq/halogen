// E2E for stale-write protection (D24): two sessions edit the same staff member, by the `updated_at` version token. A save that another save
// overtook merges the other save's changes to the fields it left alone without asking, and asks
// which value to keep where both changed a field.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/conflict-merge.mjs
//
// See `support.mjs` for the browser. It creates a staff member whose email is unique to the run.
import { base, check, checkNoErrors, launch, logIn, run, watch } from './support.mjs';

const browser = await launch();
const errors = [];

/** A logged-in session of its own, with its own cookies. */
async function session() {
    const context = await browser.newContext();
    const page = await context.newPage();
    watch(page, errors);
    await logIn(page);
    return page;
}

const name = (page) => page.getByLabel('Name', { exact: true });
const email = (page) => page.getByLabel('Email', { exact: true });

/** Saves the page's edit form and waits for the edit page it lands back on. */
async function save(page) {
    const edit = page.url().split('?')[0];
    const landed = page.waitForResponse(
        (response) => response.request().method() === 'GET' && response.url().split('?')[0] === edit,
    );
    await page.getByRole('button', { name: 'Save changes', exact: true }).click();
    await landed;
}

/** Saves a form that another save overtook: it lands back, merges, and saves again without asking. */
async function saveMerging(page) {
    const saves = [];
    page.on('request', (request) => request.method() === 'PATCH' && saves.push(JSON.parse(request.postData() ?? '{}')));
    await save(page);
    await page.waitForFunction(() => !document.querySelector('button[type=submit][disabled]'));
    await page.getByText('Saved.').first().waitFor();
    return saves;
}

try {
    const mine = await session();
    const theirs = await session();

    await mine.goto(`${base}/admin/staff/create`);
    await name(mine).fill(`Conflict Tester ${run}`);
    await email(mine).fill(`conflict-${run}@example.com`);
    await mine.getByRole('tab', { name: 'Security' }).click();
    await mine.getByLabel('Password', { exact: true }).fill('a-password');
    await mine.getByLabel('Confirm password', { exact: true }).fill('a-password');
    await mine.getByRole('button', { name: 'Create', exact: true }).click();
    await mine.waitForURL(/\/admin\/staff\/\d+\/edit/);
    const edit = mine.url().split('?')[0];
    await mine.goto(edit);
    await theirs.goto(edit);

    // They rename the user while this session changes only the email: the save merges their name.
    await name(theirs).fill('Their Name');
    await save(theirs);
    await email(mine).fill(`mine-${run}@example.com`);
    const saves = await saveMerging(mine);
    check(saves.length === 2, 'the overtaken save is sent again, merged');
    check(saves[1].version !== saves[0].version, 'the merged save carries the current version');
    check(saves[1].name === 'Their Name', 'the merged save keeps their name');
    check((await mine.getByRole('alertdialog').count()) === 0, 'changes to different fields open no dialog');
    await mine.reload();
    check((await name(mine).inputValue()) === 'Their Name', 'their name is saved');
    check((await email(mine).inputValue()) === `mine-${run}@example.com`, 'my email is saved');

    // Both rename the user: the save asks which name to keep, and takes theirs.
    await theirs.reload();
    await name(theirs).fill('Their Second Name');
    await save(theirs);
    await name(mine).fill('My Name');
    await save(mine);
    const dialog = mine.getByRole('alertdialog');
    await dialog.waitFor();
    check(await dialog.getByText('Someone else saved this record').isVisible(), 'overlapping changes open the dialog');
    check(await dialog.getByText('Their Second Name').isVisible(), 'the dialog shows their value');
    check(await dialog.getByText('My Name').isVisible(), 'the dialog shows mine');
    await dialog.getByRole('radio', { name: 'Take theirs' }).click();
    const resolved = mine.waitForResponse((response) => response.request().method() === 'PATCH');
    await dialog.getByRole('button', { name: 'Save', exact: true }).click();
    await resolved;
    await mine.getByText('Saved.').first().waitFor();
    await mine.reload();
    check((await name(mine).inputValue()) === 'Their Second Name', 'taking theirs saves their name');

    checkNoErrors(errors);
} finally {
    await browser.close();
}
