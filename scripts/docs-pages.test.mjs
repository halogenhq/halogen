// Checks `docs/` against the `writing-halogen-docs` skill: the sidebars, the front matter, the language blocks, the
// samples that each language includes from its Shop by region, the previews, the headings, links and anchors of each
// language's rendering. It reads the pages with the parser and plugins that halogenhq.dev uses.
import assert from 'node:assert/strict';
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { basename, dirname, join, relative, resolve, sep } from 'node:path';
import { test } from 'node:test';

import { frontmatter } from 'fumadocs-core/content/md/frontmatter';
import { remarkGfm } from 'fumadocs-core/mdx-plugins/remark-gfm';
import { remarkHeading } from 'fumadocs-core/mdx-plugins/remark-heading';
import { remark } from 'remark';
import remarkDirective from 'remark-directive';

import {
    docs,
    includeTarget,
    isInclude,
    isOneTree,
    isSeparator,
    languageOf,
    languageOfFile,
    languages,
    meta,
    oldTrees,
    pages,
    read,
    render,
    repository,
    source,
    sourceLine,
    walk,
} from './docs-pages.mjs';

const slugs = languages.map(({ slug }) => slug);
const shop = Object.fromEntries(languages.map(({ slug, shop }) => [slug, join(repository, shop)]));
const at = (file, line) => `${relative(repository, file)}${line ? `:${line}` : ''}`;
// Where line `line` of a language's rendering of the page at `file` comes from.
const from = (file, line, language) =>
    isOneTree(file) && language !== 'shared'
        ? `${at(file, sourceLine(readFileSync(file, 'utf8'), language, file, line))} (${language})`
        : at(file, line);
const isFile = (path) => statSync(path, { throwIfNoEntry: false })?.isFile() ?? false;
const isDir = (path) => statSync(path, { throwIfNoEntry: false })?.isDirectory() ?? false;

// The files under `dir` whose name ends with `extension`, outside build output, sorted.
function files(dir, extension) {
    return readdirSync(dir, { recursive: true, withFileTypes: true })
        .filter((entry) => entry.isFile() && entry.name.endsWith(extension))
        .map((entry) => join(entry.parentPath, entry.name))
        .filter((file) => !/[/\\](target|node_modules)[/\\]/.test(relative(dir, file)))
        .sort();
}

function folders(dir) {
    return readdirSync(dir, { recursive: true, withFileTypes: true })
        .filter((entry) => entry.isDirectory())
        .map((entry) => join(entry.parentPath, entry.name))
        .sort();
}

// `<page>.<language>.md`: the language of a page that holds one language's whole page.
function variantOf(file) {
    const variant = /\.([a-z]+)\.md$/.exec(basename(file))?.[1];
    return slugs.includes(variant) ? variant : undefined;
}

// What halogenhq.dev parses: remark-directive's `:30` or `halogen:doctor` in prose stays text, and each heading gets
// Fumadocs' ID.
function restoreDirectives(markdown) {
    return (tree) =>
        walk(tree, (node) => {
            if (!node.children) return;
            node.children = node.children.flatMap((child) =>
                (child.type === 'textDirective' || child.type === 'leafDirective') && !isInclude(child)
                    ? [{ type: 'text', value: markdown.slice(child.position.start.offset, child.position.end.offset) }]
                    : [child],
            );
        });
}

// `key="value" key='value'` pairs, each key once, or undefined when the text isn't that.
function attributes(text) {
    const found = {};
    let rest = text.trim();
    while (rest) {
        const match = /^([^\s=]+)=(["'])(.*?)\2\s*/s.exec(rest);
        if (!match || match[1] in found) return;
        found[match[1]] = match[3];
        rest = rest.slice(match[0].length);
    }
    return found;
}

// A Markdown file as halogenhq.dev reads it: its front matter, headings, includes, code blocks and links, with the
// lines of the text that `markdown` is.
function analyze(markdown, file) {
    const { data, content, matter } = (() => {
        try {
            return { ...frontmatter(markdown), error: undefined };
        } catch (error) {
            return { data: undefined, content: markdown, matter: '', error };
        }
    })();
    const shift = matter.split('\n').length - 1;
    const line = (node) => node.position.start.line + shift;
    const processor = remark()
        .use(remarkDirective)
        .use(remarkGfm)
        .use(restoreDirectives, content)
        .use(remarkHeading, { generateToc: false });
    const tree = processor.runSync(processor.parse(content), { path: file, value: content });

    const page = { file, data, body: content, headings: [], includes: [], sequence: [], links: [], loose: [] };
    walk(tree, (node) => {
        if (node.type === 'heading') {
            page.headings.push({ depth: node.depth, id: node.data.hProperties.id, line: line(node) });
        } else if (isInclude(node)) {
            const { path, region } = includeTarget(node);
            const meta = attributes(node.attributes?.meta ?? '');
            const include = { line: line(node), path, region, attributes: node.attributes ?? {}, meta };
            include.file = resolve(dirname(file), path);
            page.includes.push(include);
            page.sequence.push(include);
            return 'skip';
        } else if (node.type === 'code') {
            page.sequence.push({ line: line(node), lang: node.lang ?? '', value: node.value });
        } else if (node.type === 'link' || node.type === 'image' || node.type === 'definition') {
            page.links.push({ url: node.url, image: node.type === 'image', line: line(node) });
        } else if (node.type === 'paragraph' && content.startsWith('::', node.position.start.offset)) {
            page.loose.push(line(node));
        }
    });
    return page;
}

// Each page that a language has, `page` to its rendering, and the shared pages.
const renderings = new Map(
    [...slugs, 'shared'].map((language) => [
        language,
        new Map(pages(language).map(({ page, file }) => [page, analyze(read(file, language), file)])),
    ]),
);

// Every page's file, as written.
const written = files(docs, '.md').map((file) => analyze(readFileSync(file, 'utf8'), file));

const anchors = new Map();

// The anchors of the Markdown file at `file` as `language` reads it.
function anchorsOf(file, language) {
    const key = `${language}:${file}`;
    if (!anchors.has(key)) {
        const markdown = isOneTree(file) ? read(file, language) : readFileSync(file, 'utf8');
        anchors.set(key, new Set(analyze(markdown, file).headings.map(({ id }) => id)));
    }
    return anchors.get(key);
}

// The IDs of a source file's regions, each opened by a `//#region <id>` line and closed by `//#endregion <id>`, as
// Fumadocs reads them.
function regions(text) {
    const marked = (marker) =>
        new Set(
            text
                .split('\n')
                .map((line) => line.trim())
                .filter((line) => line.startsWith(marker))
                .map((line) => line.slice(marker.length).trim()),
        );
    const closed = marked('//#endregion ');
    return new Set([...marked('//#region ')].filter((id) => closed.has(id)));
}

const pageOf = (region) => region.slice(0, Math.max(region.lastIndexOf('/'), 0));
const isSampleName = (name) => /^[a-z0-9]+(-[a-z0-9]+)*$/.test(name ?? '');
// Each language's guide to a release, which holds the changes that its own hosts make.
const isUpgradeGuide = (page) => /^upgrade\/\d/.test(page);

test('every folder lists its pages in its meta.json', () => {
    const problems = [];
    const sections = readdirSync(docs).filter((entry) => !oldTrees.includes(entry) && isDir(join(docs, entry)));
    const roots = isFile(join(docs, 'meta.json')) ? [docs] : [];
    for (const folder of [...roots, ...folders(docs)]) {
        const isOldRoot = slugs.some((slug) => folder === join(docs, slug));
        if (!isFile(join(folder, 'meta.json'))) {
            problems.push(`${at(folder)}: no meta.json`);
            continue;
        }
        const { title, pages: listed = [] } = meta(folder);
        if (typeof title !== 'string') problems.push(`${at(folder)}/meta.json: no title`);
        const seen = new Set();
        for (const item of listed.filter((item) => !isSeparator(item))) {
            if (seen.has(item)) problems.push(`${at(folder)}/meta.json: \`${item}\` twice`);
            seen.add(item);
            const exists =
                isFile(join(folder, `${item}.md`)) ||
                (isOneTree(join(folder, 'x')) && slugs.some((slug) => isFile(join(folder, `${item}.${slug}.md`)))) ||
                isFile(join(folder, item, 'meta.json')) ||
                (isOldRoot && sections.includes(item));
            if (!exists || /[/.[!]/.test(item))
                problems.push(`${at(folder)}/meta.json: \`${item}\` is no page or folder here`);
        }
        for (const entry of readdirSync(folder, { withFileTypes: true })) {
            const name = entry.isDirectory()
                ? entry.name
                : entry.name.endsWith('.md') && entry.name.replace(/(\.(rust|go))?\.md$/, '');
            const isRoot = folder === docs;
            if (name && !(isRoot && oldTrees.includes(name)) && !listed.includes(name)) {
                problems.push(`${at(join(folder, entry.name))}: list \`${name}\` in its meta.json`);
            }
            if (entry.isFile() && variantOf(entry.name) && isFile(join(folder, `${name}.md`))) {
                problems.push(`${at(join(folder, entry.name))}: ${name}.md is every language's page; keep one of them`);
            }
        }
    }
    if (!isFile(join(docs, 'meta.json'))) {
        const order = meta(join(docs, 'rust')).pages;
        for (const section of sections.filter((section) => !order.includes(section))) {
            problems.push(`docs/rust/meta.json: list the section \`${section}\` in its place`);
        }
    }
    for (const section of sections) {
        for (const slug of slugs.filter((slug) => existsSync(join(docs, slug, section)))) {
            // The Resources and Test and deploy lanes move the last two pages out of the old Tables folders.
            const remaining = meta(join(docs, slug, section)).pages.filter((item) => !isSeparator(item));
            const moved = meta(join(docs, section)).pages;
            const pending = (item) => ['large-tables', 'trashed-filter'].includes(item) && !moved.includes(item);
            if (section !== 'tables' || !remaining.length || !remaining.every(pending)) {
                problems.push(`docs/${slug}/${section}: the section is in docs/${section}; delete one of them`);
            }
        }
    }
    assert.deepEqual(problems, []);
});

const TYPES = ['tutorial', 'how-to', 'explanation', 'reference'];
const KEYS = ['title', 'description', 'type', 'related', 'prerequisites', 'filament', 'roadmap', 'api'];

test('every page has its front matter', () => {
    const problems = [];
    for (const page of written) {
        const { data, file } = page;
        if (!data || typeof data !== 'object') {
            problems.push(`${at(file)}: write its front matter`);
            continue;
        }
        for (const key of Object.keys(data).filter((key) => !KEYS.includes(key))) {
            problems.push(`${at(file)}: the front matter takes ${KEYS.join(', ')}, not \`${key}\``);
        }
        if (!data.title?.trim?.() || !data.description?.trim?.())
            problems.push(`${at(file)}: write its title and description`);
        if (!TYPES.includes(data.type)) problems.push(`${at(file)}: type it ${TYPES.join(', ')}`);
        if ('filament' in data && !data.filament?.trim?.())
            problems.push(`${at(file)}: name the Filament concept or drop \`filament\``);
        if ('api' in data) {
            const api = data.api ?? {};
            if (!isOneTree(file) || typeof api !== 'object' || Object.keys(api).some((key) => !slugs.includes(key))) {
                problems.push(
                    `${at(file)}: \`api\` maps each language, ${slugs.join(' or ')}, to its item, on a page of the one tree`,
                );
            }
        }
        const entries = [...(data.related ?? []), ...(data.prerequisites ?? [])];
        const readers = isOneTree(file)
            ? slugs.filter((slug) => !variantOf(file) || variantOf(file) === slug)
            : ['rust'];
        for (const entry of entries) {
            const missing = readers.filter((slug) => !source(entry, slug));
            if (missing.length) problems.push(`${at(file)}: \`${entry}\` is no page in ${missing.join(' and ')}`);
        }
        if (!page.body.trim()) problems.push(`${at(file)}: write the page body`);
    }
    assert.deepEqual(problems, []);
});

test('each language has the pages of Rust, apart from the known missing', () => {
    const problems = [];
    const [rust, go] = [renderings.get('rust'), renderings.get('go')];
    for (const [page, { file, data }] of go) {
        const twin = rust.get(page);
        if (!twin) problems.push(`${at(file)}: the Rust docs have no \`${page}\``);
        else if (twin.data?.title !== data?.title || twin.data?.type !== data?.type) {
            problems.push(
                `${at(file)}: title it \`${twin.data?.title}\` and type it ${twin.data?.type}, as the Rust page`,
            );
        }
    }
    const sections = readdirSync(docs).filter((entry) => !oldTrees.includes(entry) && isDir(join(docs, entry)));
    for (const folder of [join(docs, 'go'), ...folders(join(docs, 'go'))]) {
        const twin = join(docs, 'rust', relative(join(docs, 'go'), folder));
        if (!isFile(join(twin, 'meta.json')) || !isFile(join(folder, 'meta.json'))) continue;
        const keep = (item) =>
            isFile(join(folder, `${item}.md`)) ||
            isFile(join(folder, item, 'meta.json')) ||
            (folder === join(docs, 'go') && sections.includes(item));
        const expected = [];
        for (const item of meta(twin).pages) {
            if (isSeparator(item)) {
                if (isSeparator(expected.at(-1) ?? '')) expected.pop();
                expected.push(item);
            } else if (keep(item)) expected.push(item);
        }
        if (isSeparator(expected.at(-1) ?? '')) expected.pop();
        const title = folder === join(docs, 'go') ? 'Go' : meta(twin).title;
        const found = meta(folder);
        if (found.title !== title || JSON.stringify(found.pages) !== JSON.stringify(expected)) {
            problems.push(`${at(folder)}/meta.json: title it \`${title}\` and list ${JSON.stringify(expected)}`);
        }
    }
    const known = JSON.parse(readFileSync(join(docs, 'go', 'known-missing.json'), 'utf8')).missing;
    const listed = new Set();
    for (const { page } of known) {
        if (listed.has(page)) problems.push(`known-missing.json: \`${page}\` twice`);
        listed.add(page);
        if (!rust.has(page) || isUpgradeGuide(page))
            problems.push(`known-missing.json: \`${page}\` is no Rust page that Go mirrors`);
        if (go.has(page)) problems.push(`known-missing.json: \`${page}\` is written in Go; take it off`);
    }
    for (const page of rust.keys()) {
        if (!go.has(page) && !listed.has(page) && !isUpgradeGuide(page))
            problems.push(`known-missing.json: list \`${page}\``);
    }
    assert.deepEqual(problems, []);
});

test('the pages include their samples', () => {
    const problems = [];
    for (const { file, sequence, includes, loose } of written) {
        for (const { line } of sequence.filter(({ lang }) => slugs.includes(lang?.split(/[ ,{]/)[0]))) {
            problems.push(
                `${at(file, line)}: include the sample from its Shop, \`::include[<file>#<region>]\`, rather than typing it`,
            );
        }
        for (const line of loose) {
            problems.push(`${at(file, line)}: write the include as \`::include[<file>#<region>]{meta='title="…"'}\``);
        }
        if (file.startsWith(join(docs, 'shared'))) {
            for (const { line } of includes) problems.push(`${at(file, line)}: a sample belongs on a language's page`);
        }
    }
    assert.deepEqual(problems, []);
});

test('the language blocks and spans are well formed', () => {
    const problems = [];
    for (const file of files(docs, '.md')) {
        const markdown = readFileSync(file, 'utf8');
        const body = frontmatter(markdown).content;
        const shift = markdown.slice(0, markdown.length - body.length).split('\n').length - 1;
        const where = (node) => at(file, node.position.start.line + shift);
        const visit = (node, block) => {
            const language = languageOf(node, body);
            if (node.type === 'leafDirective' && slugs.includes(node.name)) {
                problems.push(
                    `${where(node)}: a language's block is \`:::${node.name}\`, its span \`:${node.name}[…]\``,
                );
            }
            if (language !== undefined) {
                if (!isOneTree(file)) {
                    problems.push(`${where(node)}: only a page of the one tree, docs/<section>, has language blocks`);
                } else if (variantOf(file)) {
                    problems.push(`${where(node)}: a variant is one language's page; write it without blocks`);
                } else if (block) {
                    problems.push(`${where(node)}: a language block or span holds none`);
                } else if (Object.keys(node.attributes ?? {}).length || node.children[0]?.data?.directiveLabel) {
                    problems.push(`${where(node)}: a language block or span takes no label or attributes`);
                } else if (node.children.length === 0) {
                    problems.push(`${where(node)}: write the block's or span's text`);
                }
            }
            if (isInclude(node) && block) {
                const sample = languageOfFile(includeTarget(node).path);
                if (sample && sample !== block) problems.push(`${where(node)}: a ${sample} sample in a ${block} block`);
            }
            for (const child of node.children ?? []) visit(child, language ?? block);
        };
        visit(remark().use(remarkDirective).parse(body));
    }
    assert.deepEqual(problems, []);
});

const META_KEYS = ['title', 'preview'];

// A Rust sample's region and each Go upgrade guide's: the IDs that Go Shop's regions take.
function samples() {
    const ids = new Set();
    for (const [page, { includes }] of renderings.get('rust')) {
        if (!isUpgradeGuide(page)) for (const { region } of includes) ids.add(region);
    }
    for (const [page, { includes }] of renderings.get('go')) {
        if (isUpgradeGuide(page)) for (const { region } of includes) ids.add(region);
    }
    return ids;
}

test('each include names a region of its language’s Shop', () => {
    const problems = [];
    const ids = samples();
    const found = new Map();
    const regionsOf = (file) => {
        if (!found.has(file)) found.set(file, isFile(file) ? regions(readFileSync(file, 'utf8')) : new Set());
        return found.get(file);
    };
    for (const language of slugs) {
        for (const [page, { file, includes }] of renderings.get(language)) {
            for (const include of includes) {
                const where = () => from(file, include.line, language);
                const sample = languageOfFile(include.file);
                const home = sample ? [shop[sample]] : Object.values(shop);
                if (!isFile(include.file) || !home.some((dir) => include.file.startsWith(`${dir}${sep}`))) {
                    problems.push(`${where()}: \`${include.path}\` is no file of a Shop`);
                    continue;
                }
                if (sample && sample !== language)
                    problems.push(`${where()}: a ${sample} sample on a ${language} page`);
                if (!include.meta) {
                    problems.push(`${where()}: write the attributes as {meta='title="…" preview="…"'}`);
                    continue;
                }
                for (const key of Object.keys(include.attributes).filter((key) => !['lang', 'meta'].includes(key))) {
                    problems.push(`${where()}: an include takes \`lang\` and \`meta\`, not \`${key}\``);
                }
                for (const key of Object.keys(include.meta).filter((key) => !META_KEYS.includes(key))) {
                    problems.push(`${where()}: the meta takes \`title\` and \`preview\`, not \`${key}\``);
                }
                const rejected = include.file.startsWith(join(shop.rust, 'tests', 'compile_fail') + sep);
                const lang = include.attributes.lang;
                if (rejected && lang !== 'rust,compile_fail')
                    problems.push(`${where()}: mark the rejected sample \`lang="rust,compile_fail"\``);
                if (!rejected && lang !== undefined)
                    problems.push(`${where()}: \`lang="${lang}"\` is for a case of tests/compile_fail`);
                if (rejected && !isFile(include.file.replace(/\.rs$/, '.stderr'))) {
                    problems.push(
                        `${where()}: run \`TRYBUILD=overwrite cargo test -p halogen-shop --test compile_fail\``,
                    );
                }
                if (language === 'rust' || isUpgradeGuide(page)) {
                    if (!isSampleName(include.region.startsWith(`${page}/`) && include.region.slice(page.length + 1))) {
                        problems.push(
                            `${where()}: name the region \`${page}/<n>\` or \`${page}/<name>\`, not \`${include.region}\``,
                        );
                    }
                } else if (pageOf(include.region) !== page || !ids.has(include.region)) {
                    problems.push(
                        `${where()}: the Rust page \`${page}\` includes no \`${include.region}\`: include a region by its Rust sample's ID`,
                    );
                }
                if (!regionsOf(include.file).has(include.region)) {
                    problems.push(`${where()}: ${at(include.file)} has no region \`${include.region}\``);
                }
            }
        }
    }
    assert.deepEqual(problems, []);
});

test('every region of a Shop is a sample of its page', () => {
    const problems = [];
    const included = new Set();
    for (const { includes } of renderings.get('rust').values()) {
        for (const { file, region } of includes) included.add(`${file}#${region}`);
    }
    for (const file of files(shop.rust, '.rs')) {
        for (const region of regions(readFileSync(file, 'utf8'))) {
            if (!included.has(`${file}#${region}`)) {
                problems.push(
                    `${at(file)}: the page \`${pageOf(region)}\` includes no region \`${region}\` of this file`,
                );
            }
        }
    }
    const ids = samples();
    for (const file of files(shop.go, '.go')) {
        for (const region of [...regions(readFileSync(file, 'utf8'))].filter((region) => !ids.has(region))) {
            problems.push(
                `${at(file)}: the region \`${region}\` is no Rust sample's: name it after the sample it translates`,
            );
        }
    }
    assert.deepEqual(problems, []);
});

// The sources of Rust Shop's library and of its docs crates' libraries, which build no tests.
const libraries = [
    join(shop.rust, 'src'),
    ...readdirSync(join(shop.rust, 'docs'))
        .map((crate) => join(shop.rust, 'docs', crate, 'src'))
        .filter(isDir),
];

test('every test sample is in a test target', () => {
    const problems = [];
    for (const file of libraries.flatMap((library) => files(library, '.rs'))) {
        const lines = readFileSync(file, 'utf8')
            .split('\n')
            .map((line) => line.trim());
        for (const region of regions(lines.join('\n'))) {
            const start = lines.indexOf(`//#region ${region}`);
            const end = lines.indexOf(`//#endregion ${region}`, start);
            if (
                lines.slice(start, end).some((line) => line.startsWith('#[test]') || line.startsWith('#[laravel::test'))
            ) {
                problems.push(
                    `${at(file)}: the region \`${region}\` holds a test, which runs only from a file of tests/`,
                );
            }
        }
    }
    assert.deepEqual(problems, []);
});

test('the quoted errors are the compiler’s', () => {
    const problems = [];
    for (const { file, sequence } of renderings.get('rust').values()) {
        let quotes;
        for (const item of sequence) {
            if ('region' in item) {
                quotes =
                    item.attributes.lang === 'rust,compile_fail' ? item.file.replace(/\.rs$/, '.stderr') : undefined;
                continue;
            }
            if (item.lang === 'text' && quotes) {
                const output = isFile(quotes)
                    ? readFileSync(quotes, 'utf8')
                          .split('\n')
                          .map((line) => line.trimEnd())
                    : [];
                for (const line of item.value.split('\n').filter((line) => line.startsWith('error'))) {
                    if (!output.includes(line.trimEnd()))
                        problems.push(`${from(file, item.line, 'rust')}: ${at(quotes)} has no \`${line}\``);
                }
            }
            quotes = undefined;
        }
    }
    assert.deepEqual(problems, []);
});

// The sections whose pages draw a live preview under a sample.
const PREVIEWED = ['forms', 'layouts', 'tables', 'infolists', 'actions', 'widgets', 'resources', 'notifications'];

test('every preview has its scene', () => {
    const problems = [];
    for (const { file, includes } of written) {
        const path = relative(docs, file).split(sep);
        const section = oldTrees.includes(path[0]) ? path[1] : path[0];
        for (const include of includes.filter(({ meta }) => meta?.preview !== undefined)) {
            const where = at(file, include.line);
            if (!include.meta.preview.trim()) problems.push(`${where}: describe what the preview shows in \`preview\``);
            else if (!PREVIEWED.includes(section))
                problems.push(`${where}: only the pages of ${PREVIEWED.join(', ')} have previews`);
            else if (!libraries.some((library) => include.file.startsWith(`${library}${sep}`))) {
                problems.push(`${where}: only a sample of a Rust library has a preview`);
            } else if (!isFile(join(repository, 'conformance', 'previews', `${include.region}.json`))) {
                problems.push(`${where}: freeze its scene in conformance/previews/${include.region}.json`);
            }
        }
    }
    assert.deepEqual(problems, []);
});

test('each language’s rendering of a page has its headings', () => {
    const problems = [];
    for (const { file } of written.filter(({ file }) => isOneTree(file) && !variantOf(file))) {
        const [first, ...others] = slugs.map((language) => ({
            language,
            ids: analyze(read(file, language), file)
                .headings.filter(({ depth }) => depth <= 3)
                .map(({ id }) => id),
        }));
        for (const other of others) {
            if (JSON.stringify(first.ids) !== JSON.stringify(other.ids)) {
                const missing = first.ids.filter((id) => !other.ids.includes(id));
                const extra = other.ids.filter((id) => !first.ids.includes(id));
                problems.push(
                    `${at(file)}: ${other.language}'s headings differ from ${first.language}'s, without ${JSON.stringify(missing)}, with ${JSON.stringify(extra)}, or in another order`,
                );
            }
        }
    }
    assert.deepEqual(problems, []);
});

// The blob URL of the repository's `main`, whose files and anchors resolve in the checkout.
const BLOB = 'https://github.com/halogenhq/halogen/blob/main/';

// Every link of `page`, as `language` reads it, whose file or anchor doesn't resolve. A relative link stays inside
// `root`; a docs page links relatively, and its images are the site's.
function brokenLinks({ file, links }, root, language) {
    const isDocs = file.startsWith(`${docs}${sep}`);
    const broken = [];
    for (const { url, image, line } of links) {
        const [path, anchor = ''] = url.split('#');
        let target;
        let inside = root;
        if (url.startsWith(BLOB)) {
            target = join(repository, decodeURI(path.slice(BLOB.length)));
            inside = repository;
        } else if (/^(https?|mailto):/.test(url) || (image && isDocs)) {
            continue;
        } else if (isDocs && path.startsWith('/')) {
            broken.push(`${from(file, line, language)}: ${url} (link to the page's file, relatively)`);
            continue;
        } else {
            target = path ? resolve(dirname(file), decodeURI(path)) : file;
        }
        const found = existsSync(target) && (target === inside || target.startsWith(`${inside}${sep}`));
        const anchored = !anchor || !target.endsWith('.md') || (found && anchorsOf(target, language).has(anchor));
        if (!found || !anchored) broken.push(`${from(file, line, language)}: ${url}`);
    }
    return broken;
}

test('the links and anchors resolve in each rendering', () => {
    const broken = [];
    for (const [language, pages] of renderings) {
        for (const page of pages.values())
            broken.push(...brokenLinks(page, docs, language === 'shared' ? 'rust' : language));
    }
    for (const readme of [
        'README.md',
        'rust/examples/demo/README.md',
        'rust/examples/shop/README.md',
        'go/examples/shop/README.md',
    ]) {
        const file = join(repository, readme);
        broken.push(...brokenLinks(analyze(readFileSync(file, 'utf8'), file), repository, 'rust'));
    }
    for (const crate of ['rust/halogen', 'rust/halogen-react']) {
        const file = join(repository, crate, 'README.md');
        broken.push(...brokenLinks(analyze(readFileSync(file, 'utf8'), file), join(repository, crate), 'rust'));
    }
    assert.deepEqual(broken, []);
});

test('a page renders each language’s blocks, spans, includes and links', () => {
    const file = join(docs, 'widgets', 'stats.md');
    const page = [
        '---',
        'title: T',
        '---',
        '',
        'Call :rust[`Stat::new`]:go[`widgets.NewStat`] first.',
        ':::rust',
        'Rust alone, with [routes](../rust/reference/routes.md#names).',
        ':::',
        '',
        ':::go',
        '## Go heading',
        ':::',
        '',
        '::include[../../rust/examples/shop/src/a.rs#widgets/stats/1]{meta=\'title="a.rs" preview="Cards."\'}',
        '',
        '::include[../../go/examples/shop/a.go#widgets/stats/1]{meta=\'title="a.go"\'}',
        '',
        'End :go[only Go].',
        '',
    ].join('\n');
    assert.equal(
        render(page, 'rust', file),
        [
            '---',
            'title: T',
            '---',
            '',
            'Call `Stat::new` first.',
            '',
            'Rust alone, with [routes](../rust/reference/routes.md#names).',
            '',
            '::include[../../rust/examples/shop/src/a.rs#widgets/stats/1]{meta=\'title="a.rs" preview="Cards."\'}',
            '',
            'End.',
            '',
        ].join('\n'),
    );
    assert.equal(
        render(page, 'go', file),
        [
            '---',
            'title: T',
            '---',
            '',
            'Call `widgets.NewStat` first.',
            '',
            '## Go heading',
            '',
            '::include[../../go/examples/shop/a.go#widgets/stats/1]{meta=\'title="a.go" preview="Cards."\'}',
            '',
            'End only Go.',
            '',
        ].join('\n'),
    );
    assert.equal(
        render('See [routes](../rust/reference/routes.md).\n', 'go', file),
        'See [routes](../go/reference/routes.md).\n',
    );
    assert.deepEqual(
        [sourceLine(page, 'rust', file, 7), sourceLine(page, 'rust', file, 9), sourceLine(page, 'go', file, 9)],
        [7, 14, 16],
    );
});

test('anchors follow Fumadocs and custom IDs', () => {
    const { headings } = analyze(
        '## `max_length`\n## Select::relationship\n## Look\n## Look\n## Export some columns [#export]\n## Run halogen:doctor\n',
        join(docs, 'x.md'),
    );
    assert.deepEqual(
        headings.map(({ id }) => id),
        ['max_length', 'selectrelationship', 'look', 'look-1', 'export', 'run-halogendoctor'],
    );
});

test('includes and regions read as Fumadocs reads them', () => {
    const file = join(docs, 'rust', 'forms', 'select.md');
    const page = analyze(
        [
            '---\ntitle: T\ndescription: D\ntype: how-to\n---\n\nIntro\n\n',
            '::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/2]',
            '{lang="rust,compile_fail" meta=\'title="src/admin/resources/products.rs" preview="A select."\'}\n\n',
            '```text\nerror[E0277]: no\n```\n',
        ].join(''),
        file,
    );
    assert.equal(page.data.type, 'how-to');
    const [include] = page.includes;
    assert.equal(include.line, 9);
    assert.equal(include.path, '../../../rust/examples/shop/docs/forms-fields/src/select.rs');
    assert.equal(include.region, 'forms/select/2');
    assert.equal(include.attributes.lang, 'rust,compile_fail');
    assert.equal(include.meta.preview, 'A select.');
    assert.equal(page.sequence[1].lang, 'text');
    assert.deepEqual(
        regions('//#region forms/select/1\nfn a() {}\n//#endregion forms/select/1\n    //#region forms/select/2\n'),
        new Set(['forms/select/1']),
    );
    assert.ok(isSampleName('3') && isSampleName('edit-of') && !isSampleName('Edit') && !isSampleName(''));
});
