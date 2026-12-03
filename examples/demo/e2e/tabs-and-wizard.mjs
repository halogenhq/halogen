// E2E for Tabs and the Wizard (P29): the Staff form's vertical tabs, which keep the open tab in the URL and mark a tab
// whose field fails to save, and the Issue wizard, whose "Next" asks the server to validate the step over
// Precognition, writes nothing, and opens the next step only once it passes.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, whose issues are numbered from
// 1, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/tabs-and-wizard.mjs
//
// See `support.mjs` for the browser. It creates a draft issue whose number and subject are unique to the run.
import { base, check, checkNoErrors, launch, logIn, run, watch } from './support.mjs';

const browser = await launch();
const errors = [];
const page = watch(await browser.newPage(), errors);
const viteRequests = [];
const precognition = [];
page.on('request', (request) => {
    if (/:517\d\//.test(request.url())) viteRequests.push(request.url());
    if (request.headers()['precognition'] === 'true') precognition.push(request);
});

const tab = (name) => page.getByRole('tab', { name });
const selected = async (name) => (await tab(name).getAttribute('aria-selected')) === 'true';
const nextStep = () => page.getByRole('button', { name: 'Next' });

/** Clicks Next and returns the Precognition response that validates the step. */
async function validate() {
    const answered = page.waitForResponse((response) => response.request().headers()['precognition'] === 'true');
    await nextStep().click();
    return answered;
}

try {
    await logIn(page);

    // Tabs: the open tab follows the URL, and a field that fails to save marks its tab.
    await page.goto(`${base}/admin/staff/create`);
    check(
        (await page.locator('[data-orientation="vertical"]').filter({ has: tab('Profile') }).count()) > 0,
        "a person's settings read down a vertical list of tabs",
    );
    check(await selected('Profile'), 'the first tab opens');
    await tab('Beats').click();
    await page.waitForURL(`${base}/admin/staff/create?tab=beats`);
    check(await page.getByRole('checkbox', { name: 'News', exact: true }).isVisible(), 'a tab shows its fields and the URL names it');
    await page.reload();
    check(await selected('Beats'), 'a reload opens the tab that the URL names');

    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.getByRole('tab', { name: 'Profile', selected: true }).waitFor({ timeout: 5000 });
    check(true, "the tab of a field that fails the browser's validation opens");
    await page.getByLabel('Name', { exact: true }).fill(`Tab Tester ${run}`);
    // Taken by the seeded admin, which only the server knows.
    await page.getByLabel('Email', { exact: true }).fill('test@example.com');
    await tab('Security').click();
    await page.getByLabel('Password', { exact: true }).fill('a-password');
    await page.getByLabel('Confirm password', { exact: true }).fill('a-password');
    await tab('Beats').click();
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await tab(/Profile.*1 error/).waitFor();
    check(true, 'a field that fails to save marks its inactive tab');
    check(await selected('Beats'), 'the open tab stays open after the failed save');
    check(!(await tab('Beats').textContent()).includes('error'), 'a tab without errors has no badge');

    // The wizard: a step with invalid input sends one Precognition request, writes nothing, and stays.
    await page.goto(`${base}/admin/issues/create`);
    check(!(await page.getByRole('button', { name: 'Create', exact: true }).isVisible()), 'only the last step submits');
    const rejected = await validate();
    check(rejected.status() === 422, 'the server rejects the step');
    check(rejected.headers()['precognition'] === 'true', 'the answer is a Precognition answer');
    await page.getByText('The number field is required.').waitFor();
    check(precognition.length === 1, 'the step makes one Precognition request');
    const only = precognition[0].headers()['precognition-validate-only'].split(',');
    check(
        only.includes('number') && only.includes('subject') && !only.includes('sections'),
        `it validates the step's fields only: ${only}`,
    );
    check(new URL(page.url()).searchParams.get('step') === null, "the step doesn't advance");

    // A number that a seeded issue already has fails on the server alone.
    await page.getByLabel('Number', { exact: true }).fill('1');
    await page.getByLabel('Subject', { exact: true }).fill(`The Forge Weekly ${run}`);
    check((await validate()).status() === 422, 'the server rejects a number already taken');
    await page.getByText('The number has already been taken.').waitFor();

    await page.getByLabel('Number', { exact: true }).fill(String(1000 + (Number.parseInt(run, 36) % 1_000_000)));
    check((await validate()).status() === 204, 'the server accepts the valid step');
    await page.getByRole('button', { name: 'Add a section' }).waitFor();
    await page.waitForURL(/[?&]step=sections/);
    check(true, 'the next step opens, and the URL names it');

    check((await validate()).status() === 204, 'an issue may go on without sections yet');
    await page.getByText('Issues go out on Hanoi time').waitFor();
    await page.getByRole('group', { name: 'Track opens' }).getByRole('button', { name: 'Yes' }).click();
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/issues\/\d+\/edit/);
    check(precognition.length === 4, 'the save itself is no Precognition request');
    check(true, 'the last step saves the issue');

    // The rejected steps answer 422, and Chromium names each invalid control that a closed tab hides as it focuses
    // the first one.
    const unexpected = errors.filter((error) => !error.includes('422') && !/^An invalid form control .* is not focusable\.$/.test(error));
    checkNoErrors(unexpected);
    check(viteRequests.length === 0, 'no requests to Vite');
} finally {
    await browser.close();
}
