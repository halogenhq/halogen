// E2E for the host registry (T34.3): the demo's asset module registers a page, a field, a column and an entry with the
// panel's own React. The Calendar page renders inside the persistent layout, with no document swap and the sidebar
// left mounted; the venue form's map picker gets its typed props and round-trips its value through a save, which the
// venues table's location column and the View page's location entry then show.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, whose meetups fall in every
// month, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/custom-components.mjs
//
// See `support.mjs` for the browser. It creates a venue named for the run.
import { base, check, checkNoErrors, launch, logIn, run, watch } from './support.mjs';

const browser = await launch();
const errors = [];
const page = watch(await browser.newPage(), errors);
const venue = `The Anvil Room ${run}`;

try {
    await logIn(page);

    // The host page arrives by an Inertia visit: the document, its sidebar and React's tree stay.
    const sidebar = page.locator('[data-sidebar="sidebar"]').first();
    await sidebar.evaluate((element) => {
        element.dataset.e2eMark = 'kept';
        window.e2eDocument = 'kept';
    });
    await sidebar.getByRole('link', { name: 'Calendar' }).click();
    await page.waitForURL(`${base}/admin/calendar`);
    const calendar = page.locator('[data-calendar]');
    await calendar.waitFor();
    check(await page.evaluate(() => window.e2eDocument === 'kept'), 'the host page renders with no document swap');
    check(
        (await page.locator('[data-sidebar="sidebar"][data-e2e-mark="kept"]').count()) === 1,
        'the sidebar does not remount',
    );
    check((await page.getByRole('heading', { name: 'Calendar', level: 1 }).count()) === 1, 'the layout shows the page title');
    const month = new Date().toISOString().slice(0, 7);
    check(
        (await calendar.getAttribute('data-calendar')) === month &&
            (await calendar.getByText(/^Meetup: /).count()) > 0,
        `the host's component renders its typed props: the meetups of ${month}`,
    );

    // The host field gets its props from the server, and its value round-trips through a save.
    await page.goto(`${base}/admin/venues/create`);
    await page.getByLabel('Name', { exact: true }).fill(venue);
    await page.getByLabel('Capacity', { exact: true }).fill('60');
    await page.getByLabel('Address', { exact: true }).fill('12 Hang Bac');
    await page.getByLabel('City', { exact: true }).fill('Hanoi');
    await page.getByLabel('Country', { exact: true }).fill('VN');
    const picker = page.locator('[data-map-picker]');
    check((await picker.getByText('Zoom 12').count()) === 1, 'the map picker shows the zoom of its props');
    await picker.getByRole('button', { name: 'Use the center' }).click();
    check(
        (await picker.getByLabel('Latitude').inputValue()) === '21.0285' &&
            (await picker.getByLabel('Longitude').inputValue()) === '105.8542',
        'the center comes from the typed props',
    );
    await picker.getByLabel('Longitude').fill('105.85');
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/venues\/\d+\/edit$/);
    const edit = page.url();
    await picker.waitFor();
    check(
        (await picker.getByLabel('Latitude').inputValue()) === '21.0285' &&
            (await picker.getByLabel('Longitude').inputValue()) === '105.85',
        'the saved location comes back into the picker',
    );

    // The host column shows the location as a link to the map, at the zoom of its own props.
    await page.goto(`${base}/admin/venues?search=${run}`);
    const link = page.locator('tbody tr').filter({ hasText: venue }).getByRole('link', { name: '21.0285, 105.8500' }).last();
    await link.waitFor();
    check(
        (await link.getAttribute('href')).endsWith('#map=15/21.0285/105.85'),
        'the location column links to the map at its zoom',
    );

    // The host entry shows it on the View page.
    await page.goto(edit.replace(/\/edit$/, ''));
    const entry = page.getByRole('link', { name: 'Open the map at 21.0285, 105.8500' });
    await entry.waitFor();
    check((await entry.getAttribute('href')).endsWith('#map=16/21.0285/105.85'), 'the location entry links to the map');

    checkNoErrors(errors);
} finally {
    await browser.close();
}
