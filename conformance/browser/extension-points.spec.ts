// What the Headline notice plugin adds through the panel's extension points, on every renderer: its stylesheet, which
// styles its banner under the heading of a post's edit page with the panel's tokens.
import { audit, expect, headlineNotice, signIn, test } from './support';

test("the plugin's stylesheet styles its banner", async ({ page }) => {
    await signIn(page, 'admin');
    await page.goto('/admin/forge/posts/1/edit');
    const banner = headlineNotice(page);
    await expect(banner).toBeVisible();
    expect(
        await banner.evaluate((element) => getComputedStyle(element).borderTopStyle),
        "`headline-notice.css`, linked after the panel's stylesheet, draws the banner's border",
    ).toBe('solid');
    const [heading, box] = await Promise.all([
        page.getByRole('heading', { level: 1 }).boundingBox(),
        banner.boundingBox(),
    ]);
    expect(box!.y - (heading!.y + heading!.height), 'the banner keeps clear of the heading').toBeGreaterThan(0);
    await audit(page, "a post's edit page with the plugin's banner");
});
