// Field behaviour: a category's slug follows its name until the user edits the slug, in the list's create modal and in
// its edit modal, and the Post form shows its canonical URL disabled, with a hint, and never submits it. It creates two
// categories named for the run, and saves a seeded syndicated post unchanged. A category's colour picker draws its area
// and its hue as gradients. A post's category select says when its search finds nothing, is loading and has failed, and
// typing in it replaces the chosen name. A meetup's speakers take the keyboard's focus as they come and go.
import { expect, records, staff, test, toast } from './support';

test.use({ storageState: staff('admin') });

test("a category's slug follows its name, and a disabled field submits nothing", async ({ page, run }) => {
    const name = page.getByLabel('Name', { exact: true });
    const slug = page.getByLabel('Slug', { exact: true });

    // The slug follows the name as the user types it, until the user edits the slug.
    await page.goto('/admin/forge/categories?create=1');
    await name.pressSequentially(`Rust News ${run}`);
    await expect(slug, 'the slug follows the name').toHaveValue(`rust-news-${run}`);
    await expect(page.getByText('Created from the name'), "the slug's hint shows beside its label").toHaveCount(1);
    await slug.fill(`rust-${run}`);
    await name.pressSequentially(' Weekly');
    await expect(slug, 'an edited slug no longer follows the name').toHaveValue(`rust-${run}`);
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    // The category saves with the edited slug, and the modal closes on the list.
    await page.waitForURL('/admin/forge/categories');

    // In the edit modal, a slug that isn't the name's starts edited, and one that is follows it.
    await page.goto(`/admin/forge/categories?edit=rust-${run}`);
    await name.fill(`Renamed ${run}`);
    await expect(slug, "a stored slug that isn't the name's stays").toHaveValue(`rust-${run}`);
    await page.goto('/admin/forge/categories?create=1');
    await name.fill(`Go ${run}`);
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL('/admin/forge/categories');
    await page.goto(`/admin/forge/categories?edit=go-${run}`);
    await name.fill(`Go Weekly ${run}`);
    await expect(slug, "a stored slug that is the name's follows it").toHaveValue(`go-weekly-${run}`);

    // A disabled field shows its hint, and the form never submits it: a syndicated post's canonical URL, which
    // only the posts import sets, in the collapsed "Search engines" section.
    await page.goto('/admin/forge/posts?search=accessible-forms-in-practice');
    const edit = await records(page.getByRole('table', { name: 'Posts', exact: true }))
        .first()
        .getByRole('link')
        .first()
        .getAttribute('href');
    await page.goto(edit!);
    await page.getByRole('button', { name: 'Search engines' }).click();
    const canonical = page.getByLabel('Canonical URL', { exact: true });
    await expect(canonical, 'the canonical URL is disabled').toBeDisabled();
    await expect(canonical, 'it shows where the post first ran').toHaveValue(
        'https://example.org/accessible-forms-in-practice',
    );
    await expect(page.getByText('Set on import'), 'its hint shows beside its label').toHaveCount(1);
    await expect(canonical, 'its hint describes it').toHaveAttribute('aria-describedby', /canonical_url-hint/);
    const save = page.waitForRequest((request) => request.method() === 'PATCH');
    await page.getByRole('button', { name: 'Save changes', exact: true }).click();
    const body = JSON.parse((await save).postData() ?? '{}');
    expect(body, 'a disabled field submits nothing').not.toHaveProperty('canonical_url');
    expect(body, 'the other fields submit').toHaveProperty('title');
    await page.getByText('Post saved', { exact: true }).waitFor();
});

// UI SDK sets the area's and the sliders' backgrounds to gradients, which only `background-image` takes.
test("a colour's picker draws its area and its hue as gradients", async ({ page }) => {
    await page.goto('/admin/forge/categories?create=1');
    await page.getByRole('button', { name: 'Pick a color' }).click();
    const background = (part: string | RegExp) =>
        page
            .getByLabel(part, { exact: true })
            .first()
            .evaluate(
                (named) =>
                    getComputedStyle(
                        named.closest('[data-slot="color-picker-area"], [data-slot="color-picker-slider"]')!,
                    ).backgroundImage,
            );
    expect(await background(/^Color of /), 'the area shows the colours it picks from').toContain('gradient');
    expect(await background('Hue'), 'and the hue slider its hues').toContain('gradient');
});

test('a select with a search says why it shows no option, and typing replaces its choice', async ({ page, errors }) => {
    errors.allow(/503|Failed to load resource/);
    await page.goto('/admin/forge/posts?search=accessible-forms-in-practice');
    const edit = await records(page.getByRole('table', { name: 'Posts', exact: true }))
        .first()
        .getByRole('link')
        .first()
        .getAttribute('href');
    await page.goto(edit!);
    const category = page.getByRole('combobox', { name: 'Category', exact: true });
    const chosen = await category.inputValue();
    expect(chosen, 'the post has a category').not.toBe('');

    await category.click();
    await page.keyboard.type('zzz');
    await expect(category, 'what is typed replaces the chosen name').toHaveValue('zzz');
    await expect(page.getByText('No options found'), 'a search without a match says so').toBeVisible();
    await page.keyboard.press('Escape');
    await expect(category, 'Escape puts the choice back').toHaveValue(chosen);

    let answer = () => {};
    const held = new Promise<void>((resolve) => (answer = resolve));
    await page.route('**/fields/category_id/options*', async (route) => {
        await held;
        await route.fulfill({ status: 503, body: '{}' });
    });
    await page.reload();
    await category.click();
    await expect(page.getByText('Searching…'), 'the first load says that it runs').toBeVisible();
    answer();
    await expect(page.getByText("Couldn't load the options. Try again."), 'and that it failed').toBeVisible();
});

test('the focus follows a speaker added or deleted by keyboard, whom Undo puts back', async ({ page }) => {
    await page.goto('/admin/forge/meetups/6/edit');
    const speakers = page.getByRole('group', { name: 'Speakers', exact: true }).first();
    const remove = speakers.getByRole('button', { name: /^Delete / });
    await expect(remove.first()).toBeVisible();
    const count = await remove.count();
    expect(count, 'the meetup has speakers').toBeGreaterThan(1);

    await speakers.getByRole('button', { name: 'Add speaker' }).press('Enter');
    await expect(speakers.getByRole('textbox', { name: 'Name' }).last(), "a new item's first field").toBeFocused();

    await remove.first().press('Enter');
    await expect(remove).toHaveCount(count);
    await expect(speakers.getByRole('button', { name: /^Reorder / }).first(), 'the next speaker').toBeFocused();
    await toast(page, /Deleted /)
        .getByRole('button', { name: 'Undo', exact: true })
        .click();
    await expect(remove).toHaveCount(count + 1);
});
