// Validation as the user meets it: a required post title carries its mark, and an empty one gets the server's error
// under it, never the browser's bubble. It saves nothing.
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

    await title.fill('A title');
    await expect(error, 'a correction takes the error away').toBeHidden();
    await expect(title).toHaveAttribute('aria-invalid', 'false');
});
