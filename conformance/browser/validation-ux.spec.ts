// Validation as the user meets it: a required post title carries its mark, and an empty one gets the server's error
// under it, never the browser's bubble; a staff member's email that a colleague has shows its error as the admin leaves
// the field, through one Precognition request that writes nothing; and a save's button stays in place while it waits.
// It saves nothing.
import type { Request } from '@playwright/test';
import { expect, staff, test } from './support';

test.use({ storageState: staff('admin') });

test('an empty required title gets the inline error, and the label carries the mark', async ({ page, errors }) => {
    errors.allow(/status of 422/);
    await page.goto('/admin/forge/posts/create');

    const title = page.getByLabel('Title', { exact: true });
    await expect(title, 'the browser knows the title is required').toHaveAttribute('required', '');
    const field = page.getByRole('group').filter({ has: title });
    const mark = field.getByText('*', { exact: true });
    await expect(mark, 'the label carries the mark').toBeVisible();
    await expect(mark, 'which assistive technology skips').toHaveAttribute('aria-hidden', 'true');
    await expect(field.getByText('required', { exact: true }), 'and hears "required" instead').toHaveClass(/sr-only/);

    const create = page.getByRole('button', { name: 'Create', exact: true });
    const width = (await create.boundingBox())!.width;
    const saved = page.waitForResponse((response) => response.request().method() === 'POST');
    await create.click();
    await saved;
    const error = page.getByText('The title field is required.', { exact: true });
    await expect(error, "the server's words show under the field").toBeVisible();
    await expect(title, 'the error describes the field').toHaveAttribute('aria-describedby', /title-error/);
    expect(
        await title.evaluate((input: HTMLInputElement) => input.form?.noValidate),
        "the form leaves validation to the server, so the browser's own bubble never shows",
    ).toBe(true);
    expect((await create.boundingBox())!.width, 'the button keeps its width once the save is back').toBe(width);

    await title.fill('A title');
    await expect(error, 'a correction takes the error away').toBeHidden();
    await expect(title).toHaveAttribute('aria-invalid', 'false');
});

test('a taken email shows its error as the admin leaves the field, and nothing is written', async ({
    page,
    errors,
}) => {
    errors.allow(/status of 422/);
    const precognition: Request[] = [];
    page.on('request', (request) => request.headers()['precognition'] === 'true' && precognition.push(request));
    await page.goto('/admin/forge/staff/create');

    const email = page.getByLabel('Email', { exact: true });
    await email.fill('editor@example.com');
    const answered = page.waitForResponse((response) => response.request().headers()['precognition'] === 'true');
    await email.blur();
    expect((await answered).status(), 'the server rejects the taken email').toBe(422);
    await expect(page.getByText('The email has already been taken.', { exact: true })).toBeVisible();
    expect(precognition, 'one Precognition request').toHaveLength(1);
    expect(precognition[0].headers()['precognition-validate-only'], 'which names the email alone').toBe('email');
    expect(page.url(), 'the form was never submitted').toMatch(/\/admin\/forge\/staff\/create$/);
});
