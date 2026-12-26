// The docs' pages in each language. A page, `docs/<section>/<page>.md`, is written once and rendered for each language:
// a block `:::rust` and a span `:rust[…]` show in Rust alone, an include shows in its file's language, a table with a
// column for each language keeps the reader's, and `<page>.<language>.md` is one language's whole page. A page or a
// section that `docs/known-missing.json` lists for a language isn't in that language's docs. An include of
// `packages/{renderer}/samples` and a fence that names `{renderer}` show once for each renderer, as tabs. `docs/shared`
// names no language. `writing-halogen-docs` describes the format; `docs.mjs`, `docs-pages.test.mjs` and halogenhq.dev
// read the pages through this module.
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { basename, dirname, extname, join, relative, resolve, sep } from 'node:path';

import { remarkGfm } from 'fumadocs-core/mdx-plugins/remark-gfm';
import { remarkHeading } from 'fumadocs-core/mdx-plugins/remark-heading';
import { toString } from 'mdast-util-to-string';
import { remark } from 'remark';
import remarkDirective from 'remark-directive';

export const repository = join(import.meta.dirname, '..');
export const docs = join(repository, 'docs');

// The languages, by the name of their blocks and variants, with the files that their samples are and the Shop that
// holds those. `title` heads its column in a table. `guidesFrom` is the minor that a language's first upgrade guide
// moves to.
export const languages = [
    { slug: 'rust', title: 'Rust', extensions: ['.rs'], shop: 'rust/examples/shop', guidesFrom: 4 },
    { slug: 'go', title: 'Go', extensions: ['.go'], shop: 'go/examples/shop', guidesFrom: 4 },
    { slug: 'php', title: 'PHP', extensions: ['.php'], shop: 'php/examples/shop', guidesFrom: 8 },
];

// The renderers that npm has: each public package of `packages/` with the stubs of the generators, by its folder.
const packages = join(repository, 'packages');
export const renderers = readdirSync(packages)
    .filter((slug) => existsSync(join(packages, slug, 'stubs')))
    .filter((slug) => !JSON.parse(readFileSync(join(packages, slug, 'package.json'), 'utf8')).private)
    .map((slug) => ({ slug, title: capitalize(slug) }));

// What a language doesn't render yet, `{ language, page, task }`: a page, or with `section` one heading of it by its ID.
export const knownMissing = JSON.parse(readFileSync(join(docs, 'known-missing.json'), 'utf8')).missing;

const slugs = languages.map(({ slug }) => slug);

const parser = remark().use(remarkGfm).use(remarkDirective);
const headings = remark().use(remarkGfm).use(remarkDirective).use(remarkHeading, { generateToc: false });

export function parse(markdown) {
    return parser.parse(markdown);
}

// The language whose sample `file` is, by its extension; undefined for a file that every language shows.
export function languageOfFile(file) {
    return languages.find(({ extensions }) => extensions.includes(extname(file)))?.slug;
}

// What an include names, split at its last `#` as Fumadocs splits it.
export function includeTarget(node) {
    const specifier = node.children.map((child) => child.value ?? '').join('');
    const hash = specifier.lastIndexOf('#');
    return hash === -1
        ? { specifier, path: specifier, region: '' }
        : { specifier, path: specifier.slice(0, hash), region: specifier.slice(hash + 1) };
}

// Whether an include names a sample that each renderer has its own file of.
export function isRendererSample(path) {
    return path.includes('/{renderer}/samples/');
}

// The path of the sample that `path`, an include's on the page at `file`, names for `renderer`: its file has the same
// name in every renderer's package, with the renderer's own extension. Undefined when the package has none.
export function rendererSample(path, file, renderer) {
    const [dir, stem] = [dirname(path), basename(path, '.{ext}')].map((part) => part.replace('{renderer}', renderer));
    const folder = resolve(dirname(file), dir);
    const sample = existsSync(folder) && readdirSync(folder).find((name) => basename(name, extname(name)) === stem);
    return sample ? `${dir}/${sample}` : undefined;
}

export function isInclude(node) {
    return node.type === 'leafDirective' && node.name === 'include';
}

// A language's block or span. A bare `:rust` is prose that remark-directive reads as a directive, so a span has a label.
export function languageOf(node, markdown) {
    if (!slugs.includes(node.name)) return;
    if (node.type === 'containerDirective') return node.name;
    if (node.type === 'textDirective' && markdown.startsWith(`:${node.name}[`, node.position.start.offset)) {
        return node.name;
    }
}

export function walk(node, visit, parent) {
    if (visit(node, parent) === 'skip') return;
    for (const child of node.children ?? []) walk(child, visit, node);
}

const FRONT_MATTER = /^---\r?\n[\s\S]*?\r?\n---\r?\n/;
const PREVIEW = /(?:^|\s)(preview="[^"]*")/;

// `markdown`, the page at `file`, as `language` reads it: its blocks and spans without their markers and
// no other language's, its tables without the other languages' columns, its includes of this language's files and of
// files that every language shows, and its links to another language's page turned to this language's. A sample of the
// renderers becomes a tab for each of `shown`. Another language's include of a region that has a preview gives this
// language's include of that region the same preview, once, after the last file of the region. A section that `missing`
// lists for this language goes, and a link to it or to a page that waits keeps its text alone.
export function render(markdown, language, file, missing = knownMissing, shown = renderers) {
    const { matter, body, edits } = plan(markdown, language, file, missing, shown);
    let out = body;
    for (const { start, end, text } of edits.toReversed()) out = out.slice(0, start) + text + out.slice(end);
    return matter + out;
}

// The line of `markdown` that line `line` of its rendering for `language` comes from.
export function sourceLine(markdown, language, file, line) {
    const { matter, body, edits } = plan(markdown, language, file);
    const shift = matter.split('\n').length - 1;
    if (line <= shift) return line;
    const rendered = render(markdown, language, file).slice(matter.length).split('\n');
    const offset = rendered.slice(0, line - shift - 1).join('\n').length + (line - shift > 1 ? 1 : 0);
    let delta = 0;
    let input;
    for (const { start, end, text } of edits) {
        if (offset < start + delta) break;
        if (offset < start + delta + text.length) {
            input = start;
            break;
        }
        delta += text.length - (end - start);
    }
    return body.slice(0, input ?? offset - delta).split('\n').length + shift;
}

// The edits that make a language's rendering of `markdown`, in order.
function plan(markdown, language, file, missing = knownMissing, shown = renderers) {
    const matter = FRONT_MATTER.exec(markdown)?.[0] ?? '';
    const body = markdown.slice(matter.length);
    const tree = parse(body);
    const lines = new Lines(body);
    const edits = [];

    const previews = new Map();
    const last = new Map();
    walk(tree, (node) => {
        if (!isInclude(node)) return;
        const { path, region } = includeTarget(node);
        const preview = PREVIEW.exec(node.attributes?.meta ?? '');
        if (preview) previews.set(region, preview[1]);
        if (languageOfFile(path) === language) last.set(region, node);
    });

    const absent = missingSections(tree, language, file, missing);
    const cut = new Set(absent.flatMap(links));
    for (const { from, until } of absent) {
        const start = from.position.start.offset;
        edits.push({ start, end: until?.position.start.offset ?? body.length, text: '' });
    }

    const gone = new Set();
    walk(tree, (node) => {
        if (gone.has(node) || absent.some(({ nodes }) => nodes.includes(node))) return 'skip';
        if (node.type === 'table') {
            const table = ownColumn(node, language, lines);
            edits.push(...table.edits);
            for (const cell of table.gone) gone.add(cell);
            return;
        }
        const own = languageOf(node, body);
        if (own !== undefined) {
            if (own !== language || node.children.length === 0) {
                edits.push(node.type === 'containerDirective' ? lines.remove(node) : removeSpan(body, node));
                return 'skip';
            }
            edits.push(...(node.type === 'containerDirective' ? lines.unwrap(node) : unwrapSpan(node)));
            return;
        }
        if (node.type === 'link' && (cut.has(node.url) || isMissing(node.url, file, language, missing))) {
            edits.push(...unwrapSpan(node));
            return;
        }
        if (node.type === 'link' || node.type === 'definition') {
            const url = localize(node.url, file, language);
            const raw = body.slice(node.position.start.offset, node.position.end.offset);
            const at =
                node.type === 'link' ? raw.lastIndexOf(`(${node.url}`) + 1 : raw.indexOf(node.url, raw.indexOf(']:'));
            if (url !== node.url && at > 0) {
                const start = node.position.start.offset + at;
                edits.push({ start, end: start + node.url.length, text: url });
            }
        }
        if (node.type === 'code' && RENDERER.test(node.value)) {
            edits.push(span(node, node, fences(body, node, shown)));
            return;
        }
        if (!isInclude(node)) return;
        const target = includeTarget(node);
        const sample = languageOfFile(target.path);
        if (isRendererSample(target.path)) {
            edits.push(span(node, node, samples(node, target, file, shown)));
        } else if (sample !== undefined && sample !== language) {
            edits.push(lines.remove(node));
        } else if (previews.has(target.region) && last.get(target.region) === node && !PREVIEW.test(node.attributes?.meta ?? '')) {
            const meta = [node.attributes?.meta, previews.get(target.region)].filter(Boolean).join(' ');
            edits.push(span(node, node, include(target.specifier, { ...node.attributes, meta })));
        }
        return 'skip';
    });

    return { matter, body, edits: edits.sort((a, b) => a.start - b.start) };
}

const titles = languages.map(({ title }) => title);

// The edits that leave `language`'s column alone in a table that has one for each language, under a heading that names
// none, and the cells that go with the others. A row whose cell is empty has nothing for the reader, so it goes whole.
function ownColumn(table, language, lines) {
    const [head, ...rows] = table.children;
    const names = head.children.map((cell) => toString(cell));
    const own = names.indexOf(languages.find(({ slug }) => slug === language).title);
    const others = names.flatMap((name, at) => (at !== own && titles.includes(name) ? [at] : []));
    if (own === -1 || others.length === 0) return { edits: [], gone: [] };

    const heading = ['Option', ...titles].includes(names[0]) ? 'Method' : 'In code';
    const [name] = head.children[own].children;
    const edits = [{ start: name.position.start.offset, end: name.position.end.offset, text: heading }];
    const gone = [];
    for (const row of [head, ...rows]) {
        if (row !== head && !toString(row.children[own] ?? {}).trim()) {
            edits.push(lines.remove(row));
            gone.push(...row.children);
            continue;
        }
        for (const at of others.filter((at) => row.children[at])) {
            const { start, end } = row.children[at].position;
            // The last cell's text holds the row's closing bar, which stays.
            edits.push({ start: start.offset, end: end.offset - (at === row.children.length - 1 ? 1 : 0), text: '' });
            gone.push(row.children[at]);
        }
    }
    const start = lines.next(head.position.start.offset);
    const end = lines.next(start);
    const delimiters = lines.text.slice(start, end).trim().split('|').slice(1, -1);
    const kept = delimiters.filter((_, at) => !others.includes(at));
    edits.push({ start, end, text: `|${kept.join('|')}|\n` });
    return { edits, gone };
}

const RENDERER = /\{[rR]enderer\}/;

function capitalize(slug) {
    return slug[0].toUpperCase() + slug.slice(1);
}

// What the site reads as one tab of the renderers. One renderer has no tab, since there is nothing to choose.
function tab(meta, { title }, shown) {
    const choice = shown.length > 1 ? `tab="${title}" tab-group="renderer"` : undefined;
    return [meta, choice].filter(Boolean).join(' ');
}

// An include of each renderer's file of a sample. `{ext}` stays where a package has no such file, which the tests name.
function samples(node, { path, region }, file, shown) {
    const written = shown.map((renderer) => {
        const sample = rendererSample(path, file, renderer.slug) ?? path.replace('{renderer}', renderer.slug);
        const meta = tab(node.attributes?.meta?.replaceAll('.{ext}', extname(sample)), renderer, shown);
        const { meta: _, ...attributes } = node.attributes ?? {};
        return include(region ? `${sample}#${region}` : sample, meta ? { ...attributes, meta } : attributes);
    });
    return written.join('\n\n');
}

// A fence for each renderer, with its name in place of `{renderer}` and `{Renderer}`.
function fences(markdown, node, shown) {
    const text = markdown.slice(node.position.start.offset, node.position.end.offset);
    const written = shown.map((renderer) => {
        const named = text.replaceAll('{renderer}', renderer.slug).replaceAll('{Renderer}', renderer.title);
        if (shown.length === 1) return named;
        const meta = tab(node.meta?.replace(/^\{(.*)\}$/, '$1'), renderer, shown);
        return named.replace(/^(`+\w*).*/, `$1 ${meta}`);
    });
    return written.join('\n\n');
}

// A remark plugin that gives each PHP sample the imports it needs. It runs after Fumadocs' `remarkInclude`, on a page
// that `render` wrote. A sample that is a whole file gets every import it lacks, and any other gets the ones that its
// section, from one H2 to the next, hasn't shown. The caller passes its own `replaceSource`, since Fumadocs keeps a
// page's edits inside the copy of the package that made them.
export function remarkPhpImports({ replaceSource }) {
    return (tree, page) => {
        const markdown = String(page);
        const shown = new Set();
        walk(tree, (node) => {
            if (node.type === 'heading' && node.depth === 2) shown.clear();
            if (node.type !== 'code' || node.lang !== 'php') return;
            const { start, end } = node.position;
            const path = /^::include\[([^\]\n]+)#[^#\]\n]+\]/.exec(markdown.slice(start.offset, end.offset))?.[1];
            if (!path) return;
            node.value = withImports(node.value, resolve(dirname(page.path), path), TITLE.exec(node.meta ?? '')?.[1], shown);
            let fence = '```';
            while (node.value.includes(fence)) fence += '`';
            replaceSource(page, node, `${[`${fence}php`, node.meta].filter(Boolean).join(' ')}\n${node.value}\n${fence}`);
        });
    };
}

const TITLE = /(?:^|\s)title="([^"]*)"/;
const PHP_IMPORT = /^use (?:(function|const) )?([\w\\]+)(?: as (\w+))?;$/gm;
const PHP_TYPE = /^(?:final |abstract |readonly )*(?:class|enum|interface|trait) (\w+)/gm;
// The heredocs, strings and comments of PHP code. `#[` opens an attribute.
const PHP_TEXT = /<<<(['"]?)(\w+)\1\n[\s\S]*?\n\s*\2\b|'(?:[^'\\]|\\.)*'|"(?:[^"\\]|\\.)*"|(?:\/\/|#(?!\[)).*|\/\*[\s\S]*?\*\//g;
// The type after a doc block's tag, as in `@param Collection<int, Order> $orders`.
const PHP_DOC_TYPE = /@[\w-]+ +(?:[^\s<({]|[<({].*[>)}])+/g;
const PHP_NAME = /(?<![\w$\\]|->|::|\b(?:function|const|case|class|enum|interface|trait) )[a-z_]\w*\b(?!\\)/gi;
// The namespace of the classes that only the Shop has, for its samples.
const SAMPLES = 'Docs\\';

// `code`, a region of the PHP file at `file`, with the imports that it needs in `title`, the reader's file. `shown` holds
// the imports that its section has shown, and gets the sample's.
function withImports(code, file, title, shown) {
    const php = readFileSync(file, 'utf8');
    const namespace = namespaceIn(php);
    const imports = importsOf(php);
    const own = importsOf(code).filter(({ line }) => php.includes(`\n${line}\n`));
    const types = [...code.matchAll(PHP_TYPE)].map(([, name]) => name);
    const isWholeFile = own.length > 0 || types.length > 0;
    const isTitled = title && (title.startsWith('app/') || namespace?.startsWith(SAMPLES));
    const home = isTitled ? namespaceOf(classOf(title)) : (namespace ?? '');

    const added = [...namesIn(code)]
        .filter((name) => !types.includes(name) && !own.some(({ alias }) => alias === name))
        .flatMap((name) => imports.find(({ alias }) => alias === name) ?? unimported(name, file, namespace) ?? [])
        .map(({ kind, name, alias }) => importOf(kind, readersClass(name), alias))
        .filter(({ name, line }) => namespaceOf(name) !== home && (isWholeFile || !shown.has(line)));
    for (const { line } of [...own, ...added]) shown.add(line);
    if (added.length === 0) return code;

    // Pint's order: the classes by name, a blank line, then the functions.
    const sorted = [...own, ...added].sort((a, b) => (sortKey(a) < sortKey(b) ? -1 : 1));
    const groups = [sorted.filter(({ kind }) => !kind), sorted.filter(({ kind }) => kind)];
    const block = groups.filter((group) => group.length > 0).map((group) => group.map(({ line }) => line).join('\n'));
    const lines = code.split('\n');
    const isOwn = (line) => own.some((written) => written.line === line);
    const before = lines.slice(0, Math.max(0, lines.findIndex(isOwn)));
    const after = lines.slice(lines.findLastIndex(isOwn) + 1).join('\n').replace(/^\n+/, '');
    return [...before, `${block.join('\n\n')}\n`, after].join('\n');
}

function sortKey({ name }) {
    return name.replaceAll('\\', ' ').toLowerCase();
}

function namespaceIn(php) {
    return /^namespace (.*);$/m.exec(php)?.[1];
}

function importOf(kind, name, alias) {
    const as = name.split('\\').at(-1) === alias ? '' : ` as ${alias}`;
    return { kind, name, alias, line: `use ${kind ? `${kind} ` : ''}${name}${as};` };
}

function importsOf(php) {
    return [...php.matchAll(PHP_IMPORT)].map(([, kind, name, alias]) => importOf(kind, name, alias ?? name.split('\\').at(-1)));
}

// The names that PHP code reads, and that the types in its doc blocks do.
function namesIn(code) {
    const bare = code.replace(PHP_TEXT, (text) => (text.startsWith('/**') ? (text.match(PHP_DOC_TYPE) ?? []).join('\n') : "''"));
    return new Set([...bare.matchAll(PHP_NAME)].map(([name]) => name));
}

// The class that `name` is where `file` doesn't import it: one of the same folder that a page shows or, in a file
// without a namespace, one of PHP's own.
function unimported(name, file, namespace) {
    if (namespace === undefined) return /^[A-Z]\w*[a-z]/.test(name) ? { name, alias: name } : undefined;
    const isNeighbour = basename(file, '.php') !== name && existsSync(join(dirname(file), `${name}.php`));
    const found = `${namespace}\\${name}`;
    return isNeighbour && !readersClass(found).startsWith(SAMPLES) ? { name: found, alias: name } : undefined;
}

function namespaceOf(name) {
    return name.slice(0, Math.max(0, name.lastIndexOf('\\')));
}

// The class of a file of the reader's application, as Laravel's Composer file autoloads it.
function classOf(title) {
    return title.replace(/^[a-z]/, (letter) => letter.toUpperCase()).replace(/\.php$/, '').replaceAll('/', '\\');
}

let readersClasses;

// The name in the reader's application of the class `name`. A class that only the Shop has is the one that a page shows
// in a file of its own, by the title of that sample, or else the first of the same short name.
function readersClass(name) {
    if (!name.startsWith(SAMPLES)) return name;
    readersClasses ??= titledClasses();
    return readersClasses.get(name) ?? readersClasses.get(name.split('\\').at(-1)) ?? name;
}

// The reader's name of each class that the pages title a PHP sample with, by the Shop's name and by the short one.
function titledClasses() {
    const classes = new Map();
    for (const { file } of pages('php')) {
        walk(parse(readFileSync(file, 'utf8')), (node) => {
            const title = isInclude(node) && TITLE.exec(node.attributes?.meta ?? '')?.[1];
            if (!title || !/^(app|tests)\/.*\.php$/.test(title)) return;
            const short = basename(title, '.php');
            const { path } = includeTarget(node);
            if (basename(path) === `${short}.php`) {
                const namespace = namespaceIn(readFileSync(resolve(dirname(file), path), 'utf8'));
                if (!classes.has(`${namespace}\\${short}`)) classes.set(`${namespace}\\${short}`, classOf(title));
            }
            if (!classes.has(short)) classes.set(short, classOf(title));
        });
    }
    return classes;
}

// The page of `docs/<section>` at `file`, as `forms/index`, or undefined for any other file.
function pageOf(file) {
    if (!file || !isRendered(file)) return;
    const page = relative(docs, file).split(sep).join('/').replace(/\.md$/, '');
    return page.replace(new RegExp(`\\.(${slugs.join('|')})$`), '');
}

// Whether `page` is the guide to a release that `language` has no upgrade to: its first release, or one before it.
export function isEarlierGuide(page, language) {
    const minor = /^prologue\/upgrade\/0-(\d+)$/.exec(page ?? '')?.[1];
    return minor !== undefined && Number(minor) < (languages.find(({ slug }) => slug === language)?.guidesFrom ?? 0);
}

// Whether `language` has no `page` yet.
function waits(page, language, missing) {
    if (isEarlierGuide(page, language)) return true;
    return missing.some((entry) => entry.language === language && entry.page === page && !entry.section);
}

// The sections of `tree`, the page at `file`, that `language` doesn't have: each from its heading to the next of its
// level or a higher one, with the nodes between them.
function missingSections(tree, language, file, missing) {
    const page = pageOf(file);
    const ids = missing.filter((entry) => entry.language === language && entry.page === page && entry.section);
    if (ids.length === 0) return [];
    headings.runSync(tree);
    const sections = [];
    for (const [at, node] of tree.children.entries()) {
        const isListed = node.type === 'heading' && ids.some(({ section }) => section === node.data.hProperties.id);
        if (!isListed || sections.some(({ nodes }) => nodes.includes(node))) continue;
        const length = tree.children.slice(at + 1).findIndex((next) => next.type === 'heading' && next.depth <= node.depth);
        const end = length === -1 ? tree.children.length : at + 1 + length;
        sections.push({ from: node, until: tree.children[end], nodes: tree.children.slice(at, end) });
    }
    return sections;
}

// The links to the headings of a section, as its own page writes them.
function links({ nodes }) {
    return nodes.filter(({ type }) => type === 'heading').map((node) => `#${node.data.hProperties.id}`);
}

// Whether `url`, a link on the page at `file` to another page, leads to a page or a section that `language` doesn't
// have.
function isMissing(url, file, language, missing) {
    if (!file || !isRendered(file) || /^([a-z]+:|#|\/)/i.test(url)) return false;
    const [path, id] = url.split('#');
    const target = resolve(dirname(file), path);
    const page = pageOf(target);
    if (waits(page, language, missing)) return true;
    const isCut = missing.some((entry) => entry.language === language && entry.page === page);
    if (!id || !isCut || !isFile(target)) return false;
    const tree = parse(readFileSync(target, 'utf8').replace(FRONT_MATTER, ''));
    return missingSections(tree, language, target, missing).flatMap(links).includes(`#${id}`);
}

function span(from, to, text) {
    return { start: from.position.start.offset, end: to.position.end.offset, text };
}

// A span that goes takes a space beside it, so the words around it keep one between them and a line starts and ends on
// a word.
function removeSpan(markdown, node) {
    const { start, end } = node.position;
    const [before, after] = [markdown[start.offset - 1], markdown[end.offset]];
    if (before === ' ' && [' ', '\n', undefined, '.', ',', ';', '!', '?', ')'].includes(after)) {
        return { start: start.offset - 1, end: end.offset, text: '' };
    }
    if ([undefined, '\n'].includes(before) && after === ' ')
        return { start: start.offset, end: end.offset + 1, text: '' };
    return { start: start.offset, end: end.offset, text: '' };
}

// A link from the page at `file` to another language's page, `<page>.<language>.md`, as the link to the same page in
// `language`.
function localize(url, file, language) {
    if (!file || /^([a-z]+:|#|\/)/i.test(url)) return url;
    const [path, hash] = url.split(/(?=#)/);
    const target = resolve(dirname(file), path);
    const variant = /\.([a-z]+)\.md$/.exec(basename(target));
    if (!target.startsWith(`${docs}${sep}`) || !slugs.includes(variant?.[1]) || variant[1] === language) return url;
    const localized = target.replace(/\.[a-z]+\.md$/, `.${language}.md`);
    return `${relative(dirname(file), localized).split(sep).join('/')}${hash ?? ''}`;
}

function unwrapSpan(node) {
    return [
        { start: node.position.start.offset, end: node.children[0].position.start.offset, text: '' },
        { start: node.children.at(-1).position.end.offset, end: node.position.end.offset, text: '' },
    ];
}

function include(specifier, attributes) {
    const written = Object.entries(attributes).map(([key, value]) =>
        value.includes('"') ? `${key}='${value}'` : `${key}="${value}"`,
    );
    return `::include[${specifier}]${written.length ? `{${written.join(' ')}}` : ''}`;
}

// The lines of a body, for the edits that take a block's lines away. A blank line stays between the blocks around
// what goes, since a directive may touch a paragraph, which would otherwise join what follows.
class Lines {
    constructor(text) {
        this.text = text;
    }

    start(offset) {
        return this.text.lastIndexOf('\n', offset - 1) + 1;
    }

    // The offset after the line that holds `offset`, its newline included.
    next(offset) {
        const end = this.text.indexOf('\n', offset);
        return end === -1 ? this.text.length : end + 1;
    }

    isBlank(start) {
        return start >= this.text.length || this.text.slice(start, this.next(start)).trim() === '';
    }

    // Whether the line before the one at `start` is blank, or there is none.
    isBlankBefore(start) {
        return start === 0 || this.isBlank(this.start(start - 1));
    }

    // The lines from `from` to `to`, with a blank line in their place when blocks stand on both sides of them, and
    // without the blank line after them when one stands before them too.
    cut(from, to) {
        const blankBefore = this.isBlankBefore(from);
        if (blankBefore && to < this.text.length && this.isBlank(to))
            return { start: from, end: this.next(to), text: '' };
        return { start: from, end: to, text: blankBefore || this.isBlank(to) ? '' : '\n' };
    }

    remove(node) {
        return this.cut(this.start(node.position.start.offset), this.next(node.position.end.offset));
    }

    unwrap(node) {
        const open = this.start(node.position.start.offset);
        const close = this.start(node.position.end.offset);
        const closed = close > node.children.at(-1).position.end.offset;
        return [this.cut(open, this.next(open)), ...(closed ? [this.cut(close, this.next(close))] : [])];
    }
}

function isFile(path) {
    return statSync(path, { throwIfNoEntry: false })?.isFile() ?? false;
}

// A page, as `widgets/stats`, `widgets/index`, `widgets` for its index or `shared/glossary`: the file that `language`
// reads it from, or undefined when the language has no such page.
export function source(page, language) {
    if (waits(page, language, knownMissing) || waits(`${page}/index`, language, knownMissing)) return;
    return [`${page}.${language}.md`, `${page}.md`, `${page}/index.${language}.md`, `${page}/index.md`]
        .map((file) => join(docs, file))
        .find(isFile);
}

// Whether `file` is a page of `docs/<section>`, which each language renders, rather than a shared one.
export function isRendered(file) {
    return file.startsWith(`${docs}/`) && !file.startsWith(`${docs}/shared/`);
}

export function isSeparator(item) {
    return item.length > 6 && item.startsWith('---') && item.endsWith('---');
}

export function meta(dir) {
    return JSON.parse(readFileSync(join(dir, 'meta.json'), 'utf8'));
}

// Each page that `language` has, `{ page, file }`, in the order of its sidebar. `shared` lists the shared pages.
export function pages(language) {
    const listed = [];
    const list = (path) => {
        for (const item of meta(join(docs, path)).pages.filter((item) => !isSeparator(item))) {
            const page = path ? `${path}/${item}` : item;
            if (isFile(join(docs, page, 'meta.json'))) {
                list(page);
            } else {
                const file = source(page, language);
                if (file) listed.push({ page, file });
            }
        }
    };
    list(language === 'shared' ? 'shared' : '');
    return listed;
}

// What `language` reads of the page at `file`: a shared page as written, any other rendered for it.
export function read(file, language) {
    const markdown = readFileSync(file, 'utf8');
    return isRendered(file) ? render(markdown, language, file) : markdown;
}
