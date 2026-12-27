// The Maps plugin on every renderer, over tiles that the suite answers itself. An organiser places a venue with a click
// on its map, which its two inputs show, and is told which one half a place lacks; the venue's card links to the place,
// and its page draws the map once it is scrolled to. By keyboard, the arrow keys move the map and Enter places the pin.
// On a phone, the zoom buttons and two taps reach another city without a drag. The meetups' filter holds the same map,
// which a venue's page fills in. The venues that the scenarios create are named for the run.
import type { Page } from '@playwright/test';

import { audit, cards, expect, records, staff, test } from './support';

test.use({ storageState: staff('admin') });

const TILES = 'https://tile.openstreetmap.org/**';

const parts = (page: Page) => {
    const picker = page.locator('maps-picker');
    return {
        map: picker.getByRole('region', { name: 'Map: click to place the pin' }),
        pin: picker.locator('.halogen-maps-pin'),
        latitude: picker.getByRole('spinbutton', { name: 'Latitude' }),
        longitude: picker.getByRole('spinbutton', { name: 'Longitude' }),
        zoom: (button: 'Zoom in' | 'Zoom out') => picker.getByRole('button', { name: button, exact: true }),
    };
};

async function describe(page: Page, venue: string) {
    await page.goto('/admin/forge/venues/create');
    await page.getByLabel('Name', { exact: true }).fill(venue);
    await page.getByLabel('Capacity', { exact: true }).fill('60');
    await page.getByLabel('Street', { exact: true }).fill('12 Hang Bac');
    await page.getByLabel('City', { exact: true }).fill('Hanoi');
    await page.getByRole('combobox', { name: 'Country', exact: true }).click();
    await page.getByRole('option', { name: 'Vietnam', exact: true }).click();
}

test('a place in a form, a list and a page', async ({ page, run }) => {
    const venue = `The Anvil Room ${run}`;
    await describe(page, venue);
    const { map, pin, latitude, longitude } = parts(page);
    await expect(pin, 'a venue without a place has no pin').toHaveCount(0);
    // The map starts at Hanoi, so a click on its middle places the venue there.
    await map.click();
    await expect(latitude, 'a click on the map writes its latitude').toHaveValue(/^21\.0[23]/);
    await expect(longitude, 'and its longitude').toHaveValue(/^105\.8[45]/);
    await expect(pin, 'and shows the pin').toHaveCount(1);
    await audit(page, "a venue's form");

    await longitude.fill('');
    await expect(pin, 'half a place has no pin').toHaveCount(0);
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await expect(longitude, 'and its input says what it lacks').toHaveAttribute('aria-invalid', 'true');
    await latitude.fill('21.0285');
    await longitude.fill('105.85');
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/forge\/venues\/\d+\/edit(\?|$)/);
    const edit = page.url().split('?')[0];
    await expect(latitude, 'the saved place comes back into the inputs').toHaveValue('21.0285');
    await expect(longitude, 'the saved place comes back into the inputs').toHaveValue('105.85');

    await page.goto(`/admin/forge/venues?search=${run}`);
    const card = cards(page, 'Venues').filter({ hasText: venue });
    await card.getByRole('button', { name: 'Show details' }).click();
    await expect(
        card.getByRole('link', { name: '21.0285, 105.85' }).last(),
        'the card links to the place',
    ).toHaveAttribute('href', 'https://www.openstreetmap.org/?mlat=21.0285&mlon=105.85#map=16/21.0285/105.85');
    await expect(page.locator('.leaflet-container'), 'a list draws no map').toHaveCount(0);

    let tiles = 0;
    page.on('request', (request) => {
        if (request.url().startsWith('https://tile.openstreetmap.org/')) tiles += 1;
    });
    await page.setViewportSize({ width: 1280, height: 320 });
    await page.goto(edit.replace(/\/edit$/, ''));
    const entry = page.locator('maps-entry');
    await entry.locator('.leaflet-container').waitFor({ state: 'attached' });
    await page.waitForLoadState('networkidle');
    await expect(entry, 'the map starts below the window').not.toBeInViewport();
    expect(tiles, 'a map that nobody scrolled to asks for no tile').toBe(0);
    await entry.scrollIntoViewIfNeeded();
    await expect.poll(() => tiles, 'and loads once in view').toBeGreaterThan(0);
    await expect(entry.getByRole('region', { name: 'Map' }), 'the page draws the map').toBeVisible();
    await expect(entry.getByRole('link', { name: /^21\.0285, 105\.85/ }), 'over a link to the place').toBeVisible();
});

test('a place by keyboard', async ({ page }) => {
    await page.goto('/admin/forge/venues/1/edit');
    const { map, latitude, longitude } = parts(page);
    await expect(longitude).toHaveValue('105.8532');
    await expect(map, 'the map says once how it works').toHaveAccessibleDescription(/Enter places the pin/);
    await map.focus();
    await page.keyboard.press('ArrowRight');
    // Leaflet moves the map for a quarter of a second.
    await expect(async () => {
        await page.keyboard.press('Enter');
        expect(Number(await longitude.inputValue())).toBeGreaterThan(105.854);
    }, 'an arrow moves the map, and Enter places the pin in its middle').toPass();
    expect(Number(await latitude.inputValue()), 'on the same latitude').toBeCloseTo(21.0245, 3);
});

test('a place without its tiles', async ({ page, errors }) => {
    errors.allow(/Failed to load resource/);
    await page.route(TILES, (route) => route.abort());
    await page.goto('/admin/forge/venues/1/edit');
    const { map, pin, latitude } = parts(page);
    await map.scrollIntoViewIfNeeded();
    await expect(page.locator('maps-picker')).toContainText("The map can't load. Type the coordinates instead.");
    await latitude.fill('21.03');
    await expect(latitude, 'the inputs still take a place').toHaveValue('21.03');
    await expect(pin).toHaveCount(1);
});

test("a place in a filter's form", async ({ page }) => {
    await page.goto('/admin/forge/venues/1');
    await page.getByRole('link', { name: 'Meetups nearby', exact: true }).click();
    await page.waitForURL(/\/admin\/forge\/meetups\?/);
    const meetups = records(page.getByRole('table', { name: 'Meetups', exact: true }));
    const at = (venue: string) => meetups.filter({ hasText: venue });
    await expect(
        page.getByRole('button', { name: 'Remove Within 50 km of 21.0245, 105.8532', exact: true }),
        "the venue's page opens the list around the venue",
    ).toBeVisible();
    await expect(at('The Forge Loft').first(), 'with the meetups held there').toBeVisible();
    await expect(at('Han River Studio'), 'and none of Da Nang').toHaveCount(0);

    await page.getByRole('button', { name: /^Filters/ }).click();
    const filters = page.getByRole('dialog', { name: 'Filters' });
    const { map, latitude } = parts(page);
    await expect(map, 'the popover draws the map').toBeVisible();
    await expect(latitude, "the picker reads the address's text").toHaveValue('21.0245');
    await audit(page, "the meetups' filters");
    await map.click({ position: { x: 60, y: 24 } });
    await expect(latitude, "a click on the popover's map moves the pin").toHaveValue(/^21\.[01]/);
    await expect(latitude).not.toHaveValue('21.0245');
    await filters.getByLabel('Within', { exact: true }).fill('700');
    await filters.getByRole('button', { name: /^Apply/ }).click();
    await filters.waitFor({ state: 'detached' });
    await expect(
        page.getByRole('button', { name: /^Remove Within 700 km of 21\.[01]/ }),
        'Apply looks around the pin',
    ).toBeVisible();
    await expect(at('Han River Studio').first(), '700 km from Hanoi reach Da Nang').toBeVisible();
    await expect(at('Saigon Assembly Hall'), 'and not Ho Chi Minh City').toHaveCount(0);
});

test.describe('on a phone', () => {
    test.use({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });

    test('another city without a drag', async ({ page }) => {
        await page.goto('/admin/forge/venues/1/edit');
        const { map, pin, latitude, zoom } = parts(page);
        await expect(latitude).toHaveValue('21.0245');
        await map.scrollIntoViewIfNeeded();
        const zoomBy = async (button: 'Zoom in' | 'Zoom out', times: number) => {
            for (let step = 0; step < times; step += 1) {
                await zoom(button).tap();
                // A zoom moves the map for a quarter of a second, and drops a tap meanwhile.
                await expect(map).not.toHaveClass(/leaflet-zoom-anim/);
                await page.waitForTimeout(300);
            }
        };
        await zoomBy('Zoom out', 7);
        const { width, height } = (await map.boundingBox())!;
        await map.tap({ position: { x: width / 2, y: height - 40 } });
        await expect(latitude, 'a tap places the pin far south').toHaveValue(/^1\d/);
        await zoomBy('Zoom in', 7);
        const [frame, dot] = [(await map.boundingBox())!, (await pin.boundingBox())!];
        expect(dot.x + dot.width / 2, 'the zoom keeps the pin in the middle').toBeCloseTo(
            frame.x + frame.width / 2,
            -1,
        );
        expect(dot.y + dot.height / 2, 'the zoom keeps the pin in the middle').toBeCloseTo(
            frame.y + frame.height / 2,
            -1,
        );
        await audit(page, "a venue's form on a phone");
    });
});
