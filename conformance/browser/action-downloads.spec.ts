// An admin downloads the fee statements of two writers in one file, one of whom is gone since the list showed them: the
// toast says so, the file has the other's posts, and the list lets go of its selection. It changes nothing.
import { readFileSync } from 'node:fs';

import { expect, records, SELECT_RECORD, staff, test, toast } from './support';

test.use({ storageState: staff('admin') });

test('a file of the selected records arrives with the toast of what it leaves out', async ({ page, errors }) => {
    // The run answers with the file's address in an Inertia location visit, whose 409 the browser reports.
    errors.allow(/status of 409/);
    await page.route('**/staff/bulk-actions/download-fee-statements', (route) => {
        const { keys, ...run } = route.request().postDataJSON() as { keys: string[] };
        return route.continue({ postData: JSON.stringify({ ...run, keys: [...keys, '999999'] }) });
    });
    await page.goto('/admin/forge/staff');
    const writer = records(page.getByRole('table')).filter({ hasText: 'contributor@example.com' });
    await writer.getByRole('checkbox', { name: SELECT_RECORD }).check();

    const downloading = page.waitForEvent('download');
    await page.getByRole('button', { name: 'Download fee statements' }).click();
    const download = await downloading;
    expect(download.suggestedFilename()).toBe('Fee statements.csv');
    expect(readFileSync(await download.path(), 'utf8')).toContain('Bao Le');
    await expect(toast(page, 'Download fee statements: done for 1, skipped 1')).toBeVisible();
    await expect(writer.getByRole('checkbox', { name: SELECT_RECORD })).not.toBeChecked();
    await expect(page).toHaveURL('/admin/forge/staff');
});
