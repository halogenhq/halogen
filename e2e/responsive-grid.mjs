// E2E for the responsive layout of the Post form: its `Grid::columns(Breakpoints { md: Some(2), .. })` lays
// `stage` and `tags` out side by side from the `md` breakpoint (48rem) up, and one under the other below it, while
// the form's own fields span all its columns.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/responsive-grid.mjs
//
// See `support.mjs` for the browser. It writes nothing.
import { base, check, checkNoErrors, launch, logIn, watch } from './support.mjs';

const browser = await launch();
const errors = [];
const page = watch(await browser.newPage(), errors);

/** The boxes of the grid items that hold the fields labelled `labels`, at the current width. */
function boxes(...labels) {
    return page.evaluate((labels) => {
        return labels.map((text) => {
            const label = [...document.querySelectorAll('form label')].find((label) => label.textContent === text);
            const item = label?.closest('[data-slot="grid"] > *');
            if (!item) throw new Error(`No grid item holds the field ${text}`);
            const { left, top, width } = item.getBoundingClientRect();
            return { left, top, width };
        });
    }, labels);
}

try {
    await logIn(page);

    for (const width of [1280, 800]) {
        await page.setViewportSize({ width, height: 900 });
        await page.goto(`${base}/admin/posts/create`);
        await page.getByLabel('Title', { exact: true }).waitFor();
        const [stage, tags, title] = await boxes('Stage', 'Tags', 'Title');
        check(
            stage.top === tags.top && tags.left > stage.left + stage.width - 1,
            `at ${width}px, stage and tags share a row in two columns`,
        );
        check(
            title.width > stage.width + tags.width,
            `at ${width}px, the form's own field spans the grid's width`,
        );
    }

    for (const width of [700, 375]) {
        await page.setViewportSize({ width, height: 900 });
        await page.goto(`${base}/admin/posts/create`);
        await page.getByLabel('Title', { exact: true }).waitFor();
        const [stage, tags] = await boxes('Stage', 'Tags');
        check(
            tags.top > stage.top && tags.left === stage.left && tags.width === stage.width,
            `at ${width}px, below md, tags sit under stage in one column`,
        );
    }

    checkNoErrors(errors);
} finally {
    await browser.close();
}
