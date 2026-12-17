// Stale-write protection (D24): two sessions edit the same staff member, by the `updated_at` version token, and
// neither hears the other's saves, as on a network that drops their realtime connections, through which a live form
// would take a save in as it lands (`live-forms.spec.ts`). A save that another save overtook merges the other save's
// changes to the fields it left alone without asking, and asks which value to keep where both changed a field. It
// creates a staff member whose email is unique to the run. The settings, a page with a version of its own, ask the same
// and end as the seed left them.
import type { Browser, Page } from '@playwright/test';

import { expect, logInThroughForm, test, toast } from './support';

/** A logged-in session of its own, with its own cookies, whose realtime connection never reaches the server. */
async function session(browser: Browser) {
    const page = await browser.newPage();
    // Pusher's connection to Reverb, under `/app/{key}`, which a socket that answers nothing stands in for.
    await page.routeWebSocket(
        (url) => url.pathname.startsWith('/app/'),
        () => {},
    );
    await logInThroughForm(page, 'admin');
    return page;
}

const name = (page: Page) => page.getByLabel('Name', { exact: true });
const email = (page: Page) => page.getByLabel('Email', { exact: true });
/** The toast of a save that went through. */
const saved = (page: Page) => toast(page, 'Staff member saved').first();

/** Saves the page's edit form and waits for the edit page it lands back on. */
async function save(page: Page) {
    const edit = page.url().split('?')[0];
    const landed = page.waitForResponse(
        (response) => response.request().method() === 'GET' && response.url().split('?')[0] === edit,
    );
    await page.getByRole('button', { name: 'Save changes', exact: true }).click();
    await landed;
}

/** Saves a form that another save overtook: it lands back, merges, and saves again without asking. */
async function saveMerging(page: Page) {
    const saves: Record<string, unknown>[] = [];
    // The email checks itself as the user leaves it, through a Precognition request that saves nothing.
    page.on(
        'request',
        (request) =>
            request.method() === 'PATCH' &&
            !request.headers()['precognition'] &&
            saves.push(JSON.parse(request.postData() ?? '{}')),
    );
    await save(page);
    await page.waitForFunction(() => !document.querySelector('button[type=submit][disabled]'));
    await saved(page).waitFor();
    return saves;
}

test('two sessions saving one staff member', async ({ browser, run }) => {
    const mine = await session(browser);
    const theirs = await session(browser);

    await mine.goto('/admin/forge/staff/create');
    await name(mine).fill(`Conflict Tester ${run}`);
    await email(mine).fill(`conflict-${run}@example.com`);
    await mine.getByRole('button', { name: 'Create', exact: true }).click();
    await mine.waitForURL(/\/admin\/forge\/staff\/\d+\/edit/);
    const edit = mine.url().split('?')[0];
    await mine.goto(edit);
    await theirs.goto(edit);

    // They rename the user while this session changes only the email: the save merges their name.
    await name(theirs).fill('Their Name');
    await save(theirs);
    await email(mine).fill(`mine-${run}@example.com`);
    const saves = await saveMerging(mine);
    expect(saves, 'the overtaken save is sent again, merged').toHaveLength(2);
    expect(saves[1].version, 'the merged save carries the current version').not.toBe(saves[0].version);
    expect(saves[1].name, 'the merged save keeps their name').toBe('Their Name');
    await expect(mine.getByRole('alertdialog'), 'changes to different fields open no dialog').toHaveCount(0);
    await mine.reload();
    await expect(name(mine), 'their name is saved').toHaveValue('Their Name');
    await expect(email(mine), 'my email is saved').toHaveValue(`mine-${run}@example.com`);

    // Both rename the user: the save asks which name to keep, and takes theirs.
    await theirs.reload();
    await name(theirs).fill('Their Second Name');
    await save(theirs);
    await name(mine).fill('My Name');
    await save(mine);
    const dialog = mine.getByRole('alertdialog');
    await expect(
        dialog.getByText('Someone else saved changes first'),
        'overlapping changes open the dialog',
    ).toBeVisible();
    await expect(dialog.getByText('Their Second Name'), 'the dialog shows their value').toBeVisible();
    await expect(dialog.getByText('My Name'), 'the dialog shows mine').toBeVisible();
    await dialog.getByRole('radio', { name: 'Take theirs' }).click();
    const resolved = mine.waitForResponse((response) => response.request().method() === 'PATCH');
    await dialog.getByRole('button', { name: 'Save', exact: true }).click();
    await resolved;
    await saved(mine).waitFor();
    await mine.reload();
    await expect(name(mine), 'taking theirs saves their name').toHaveValue('Their Second Name');
});

test('two sessions saving the settings', async ({ browser, run }) => {
    const mine = await session(browser);
    const theirs = await session(browser);
    const tagline = (page: Page) => page.getByLabel('Tagline', { exact: true });
    const settings = '/admin/forge/website/settings';
    await mine.goto(settings);
    await theirs.goto(settings);
    const seeded = await tagline(mine).inputValue();

    await tagline(theirs).fill(`Theirs ${run}`);
    await save(theirs);
    await expect(toast(theirs, 'Saved.').first()).toBeVisible();
    await tagline(mine).fill(`Mine ${run}`);
    await save(mine);
    const dialog = mine.getByRole('alertdialog');
    await expect(dialog.getByText(`Theirs ${run}`), 'the dialog shows their value').toBeVisible();
    await expect(dialog.getByText(`Mine ${run}`), 'the dialog shows mine').toBeVisible();
    await theirs.reload();
    await expect(tagline(theirs), 'the late save wrote nothing').toHaveValue(`Theirs ${run}`);

    await dialog.getByRole('radio', { name: 'Keep mine' }).click();
    await dialog.getByRole('button', { name: 'Save', exact: true }).click();
    await expect(toast(mine, 'Saved.').first(), 'the choice is saved on the current version').toBeVisible();
    await mine.reload();
    await expect(tagline(mine)).toHaveValue(`Mine ${run}`);

    await tagline(mine).fill(seeded);
    await save(mine);
    await expect(toast(mine, 'Saved.').first()).toBeVisible();
});
