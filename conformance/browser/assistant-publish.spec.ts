// Minh Nguyen, an editor who reads the panel in Vietnamese, asks The Forge's assistant to publish the ready posts. One
// card names them and waits for his approval beside the page, and a published post's timeline tells it as his "via the
// assistant". Publishing has no way back in the magazine, so this runs in the setup's teardown, after every scenario
// that reads the seed's ready posts.
import { fill, recordWords, words } from './backend';
import { audit, closingPattern, expect, openAssistant, ask, signIn, test } from './support';

const vi = words('vi');

test('an editor publishes the ready posts through one card, once he approves', async ({ page }) => {
    await signIn(page, 'editor');
    await page.goto('/admin/forge');
    const panel = await openAssistant(page, vi);

    const proposed = await ask(panel, vi, 'Publish the ready ones');
    const card = proposed.getByRole('region', { name: vi['assistant.proposal.heading'], exact: true });
    await expect(card.getByRole('listitem').first(), 'the card names the posts').toBeVisible();
    const approve = card.getByRole('button', { name: vi['assistant.proposal.approve'], exact: true });
    await expect(approve, 'one call proposes every ready post').toHaveCount(1);
    const first = await card.getByRole('link').first().getAttribute('href');
    expect(first, 'the card links each post that it names').not.toBeNull();
    await audit(page, 'a proposal in the assistant');
    await approve.click();
    await expect(proposed).toContainText(closingPattern('Publish the ready ones', 'vi'));
    await expect(card, 'the answered card is gone').toHaveCount(0);

    // A published post's timeline tells the publish as Minh's, under the name that The Forge gives its staff, through the
    // assistant.
    await page.goto(first!.split('?')[0].replace(/\/edit$/, ''));
    await page.getByRole('heading', { name: vi['activity.heading'], exact: true }).scrollIntoViewIfNeeded();
    const actor = fill(vi['activity.via_assistant'], { name: `Minh Nguyen (${recordWords('vi')['staff.roles.editor']})` });
    await expect(page.getByText(actor).first()).toBeVisible();
});
