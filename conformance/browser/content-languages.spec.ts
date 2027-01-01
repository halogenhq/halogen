// A form in two content languages: the admin shows an issue's preheader in English and in Vietnamese with the keyboard,
// writes both and saves them, each in its own language. The browser keeps the choice for the next issue. axe finds no
// violation with both shown. It creates a draft issue whose number and subject are unique to the run, and only reads the
// seed's draft.
import { audit, expect, saveForm, staff, test } from './support';

test.use({ storageState: staff('admin') });

test('an issue is translated with both languages shown', async ({ page, run }) => {
    const preheader = (language: string) => page.getByLabel(`Preheader (${language})`, { exact: true });
    const single = page.getByLabel('Preheader', { exact: true });
    const languages = page.getByRole('group', { name: 'Content language', exact: true });
    const both = page.getByRole('button', { name: 'Show two languages', exact: true });

    await page.goto('/admin/forge/issues/create');
    await page.getByLabel('Number', { exact: true }).fill(String(3_000_000 + (Number.parseInt(run, 36) % 1_000_000)));
    await page.getByLabel('Subject', { exact: true }).fill(`Two languages ${run}`);
    await page.getByRole('button', { name: 'Next' }).click();
    await page.getByRole('button', { name: 'Add a section' }).waitFor();
    await page.getByRole('button', { name: 'Next' }).click();
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/forge\/issues\/\d+\/edit/);
    const edit = new URL(page.url()).pathname;
    await page.goto(edit);

    await expect(single, 'the form opens in one language').toBeVisible();
    await languages.getByRole('button', { name: /^English/ }).focus();
    await page.keyboard.press('Tab');
    await expect(both, 'Tab goes from the languages to the button').toBeFocused();
    await page.keyboard.press('Space');
    await expect(both).toHaveAttribute('aria-pressed', 'true');
    await expect(both, 'the button keeps the focus').toBeFocused();
    await expect(single).toHaveCount(0);

    const subject = page
        .locator('[data-slot="input-group"]')
        .filter({ has: page.getByRole('textbox', { name: 'Subject' }) });
    await page.getByLabel('Subject', { exact: true }).focus();
    await page.keyboard.press('Tab');
    await expect(subject.getByRole('button', { name: 'Insert a merge tag' })).toBeFocused();
    await page.keyboard.press('Tab');
    await expect(preheader('English')).toBeFocused();
    await page.keyboard.type('What we read this week');
    await page.keyboard.press('Tab');
    await expect(preheader('Vietnamese'), 'Tab goes from one language to the other').toBeFocused();
    await page.keyboard.insertText('Những bài chúng tôi đọc tuần này');
    await audit(page, 'an issue in two languages');
    // The wizard saves from its last step, which the address then names.
    await page.getByRole('button', { name: 'Sending time' }).click();
    await saveForm(page);

    await page.goto(edit);
    await expect(both, 'a reload keeps both languages').toHaveAttribute('aria-pressed', 'true');
    await expect(preheader('English')).toHaveValue('What we read this week');
    await expect(preheader('Vietnamese')).toHaveValue('Những bài chúng tôi đọc tuần này');

    await page.goto('/admin/forge/issues/6/edit');
    await expect(preheader('English'), 'the next issue opens in both').toHaveValue('Our best stories of the year');
    await expect(preheader('Vietnamese')).toHaveValue('');

    await page.goto(edit);
    await both.click();
    await expect(single, 'one language shows again').toHaveValue('What we read this week');
    await languages.getByRole('button', { name: /^Vietnamese/ }).click();
    await expect(single).toHaveValue('Những bài chúng tôi đọc tuần này');
});
