// E2E for the password inputs of the Staff form's Security tab, a password typed twice: a server error keeps what the
// user typed, a save that lands back on the edit page empties both, and a later save of another field sends blank
// passwords, which keep the staff member's.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/passwords.mjs
//
// See `support.mjs` for the browser. It creates a staff member whose email is unique to the run.
import { base, check, checkNoErrors, launch, logIn, run, watch } from './support.mjs';

const browser = await launch();
const errors = [];
const page = watch(await browser.newPage(), errors);
const viteRequests = [];
page.on('request', (request) => /:517\d\//.test(request.url()) && viteRequests.push(request.url()));

const password = () => page.getByLabel('Password', { exact: true });
const confirmation = () => page.getByLabel('Confirm password', { exact: true });

/** Fills the password and its confirmation on the Security tab. */
async function type(value) {
    await page.getByRole('tab', { name: 'Security' }).click();
    await password().fill(value);
    await confirmation().fill(value);
}

/** Saves the edit form, waits for the edit page it lands back on, and returns the JSON it sent. */
async function save() {
    const edit = page.url().split('?')[0];
    const request = page.waitForRequest((request) => request.method() === 'PATCH');
    const landed = page.waitForResponse(
        (response) => response.request().method() === 'GET' && response.url().split('?')[0] === edit,
    );
    await page.getByRole('button', { name: 'Save changes', exact: true }).click();
    await landed;
    return JSON.parse((await request).postData() ?? '{}');
}

try {
    await logIn(page);

    await page.goto(`${base}/admin/staff/create`);
    await page.getByLabel('Name', { exact: true }).fill(`Password Tester ${run}`);
    await page.getByLabel('Email', { exact: true }).fill(`password-${run}@example.com`);
    await type('first-password');
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/staff\/\d+\/edit(\?|$)/);
    await page.getByRole('tab', { name: 'Security' }).click();
    check(
        (await password().inputValue()) === '' && (await confirmation().inputValue()) === '',
        'the edit page starts with empty passwords',
    );

    // A server error keeps the password the user typed.
    await type('short');
    await password().evaluate((input) => input.removeAttribute('minlength'));
    await save();
    await page.locator('#password-error').waitFor();
    check(
        (await password().inputValue()) === 'short' && (await confirmation().inputValue()) === 'short',
        'a server error keeps the typed passwords',
    );

    // A save empties the passwords, which the saved record never carries.
    await type('second-password');
    const saved = await save();
    check(
        saved.password === 'second-password' && saved.password_confirmation === 'second-password',
        'the save sends the new password and its confirmation',
    );
    await page.waitForFunction(
        () => document.querySelector('#password')?.value === '' && document.querySelector('#password_confirmation')?.value === '',
    );
    check(true, 'the save then empties both');

    // A later save of another field sends blank passwords, which keep the staff member's.
    await page.getByRole('tab', { name: 'Profile' }).click();
    await page.getByLabel('Name', { exact: true }).fill(`Password Tester Renamed ${run}`);
    const renamed = await save();
    check(renamed.password === '', `a save of another field sends a blank password: ${JSON.stringify(renamed)}`);

    // The second password is the one that logs in.
    const staff = watch(await browser.newPage(), errors);
    await staff.goto(`${base}/admin/login`);
    await staff.getByLabel('Email address').fill(`password-${run}@example.com`);
    await staff.getByLabel('Password').fill('second-password');
    await staff.getByRole('button', { name: 'Log in' }).click();
    await staff.waitForURL(`${base}/admin/verify-email`);
    check(true, 'the new staff member logs in with the second password, and verifies their email next');

    check(viteRequests.length === 0, 'no requests go to a Vite dev server');
    checkNoErrors(errors);
} finally {
    await browser.close();
}
