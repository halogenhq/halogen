// The subscribers list's selection under its column searches: a search of the Email column clears the rows selected
// before it, and "Select all" followed by a deselected row runs Unsubscribe on the readers that the column search
// matches and no other. The search finds the subscribed readers whose address has a name ending in "h", more than a
// page of them, and the scenario unsubscribes every one but the first, counting from the matches it reads. Unsubscribe
// runs on the queue, which the E2E server runs at once, so the page shows the run done under the top bar.
import { expect, records, staff, test, toast } from './support';

test.use({ storageState: staff('admin') });

test('Unsubscribe on every reader that an Email search matches but one runs on those readers alone', async ({
    page,
}) => {
    await page.goto('/admin/forge/subscribers?per_page=25');
    const readers = records(page.getByRole('table', { name: 'Subscribers', exact: true }));
    const bar = page.getByRole('region', { name: 'Selected subscribers' });
    await readers.first().waitFor();
    await page.getByRole('checkbox', { name: 'Select page' }).check();
    await expect(bar.getByRole('status')).toHaveText('25 selected');

    // The column search picks other records, so the rows selected before it are no longer selected.
    await page.getByLabel('Search Email', { exact: true }).fill('h.');
    await page.waitForURL(/search_columns%5Bemail%5D=h\.|search_columns\[email\]=h\./);
    await expect(bar, 'a column search clears the selection').toBeHidden();

    await page.getByRole('checkbox', { name: 'Select page' }).check();
    const selectAll = bar.getByRole('button', { name: /^Select all \d+ subscribers matching$/ });
    const matching = Number((await selectAll.innerText()).match(/\d+/)![0]);
    await selectAll.click();
    await expect(bar.getByRole('status')).toHaveText(`All ${matching} subscribers matching are selected.`);
    const kept = await readers.first().getByRole('cell').nth(1).innerText();
    await readers.first().getByRole('checkbox', { name: 'Select row' }).uncheck();
    const run = matching - 1;
    await expect(bar.getByRole('status')).toHaveText(`${run} of ${matching} subscribers matching are selected.`);

    await bar.getByRole('button', { name: 'Unsubscribe' }).click();
    const confirmation = page.getByRole('alertdialog', { name: `Unsubscribe (${run} subscribers)` });
    await confirmation.getByRole('button', { name: 'Unsubscribe' }).click();
    await toast(page, 'Unsubscribe is running in the background.').waitFor();
    const progress = page.getByRole('list', { name: 'Running in the background' });
    await expect(progress.getByRole('progressbar', { name: `Unsubscribe on ${run} records` })).toHaveAttribute(
        'aria-valuenow',
        '100',
    );
    await expect(progress).toContainText('Done');
    await expect(readers, 'the subscribed readers the search matches are the one kept').toHaveCount(1);
    await expect(readers.first()).toContainText(kept.trim());
});
