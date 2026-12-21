// The docs' pages in each language. A page of the one tree, `docs/<section>/<page>.md`, is written once and rendered
// for each language: a block `:::rust` and a span `:rust[…]` show in Rust alone, an include shows in its file's
// language, and `<page>.<language>.md` is one language's whole page. Until every section has moved, `docs/<language>`
// holds the sections that haven't, and its `meta.json` keeps the order of both trees' sections. `writing-halogen-docs`
// describes the format; `docs.mjs`, `docs-pages.test.mjs` and halogenhq.dev read the pages through this module.
import { readFileSync, statSync } from 'node:fs';
import { basename, dirname, extname, join, relative, resolve, sep } from 'node:path';

import { remark } from 'remark';
import remarkDirective from 'remark-directive';

export const repository = join(import.meta.dirname, '..');
export const docs = join(repository, 'docs');

// The languages, by the name of their blocks, variants and old tree, with the files that their samples are and the
// Shop that holds those.
export const languages = [
    { slug: 'rust', extensions: ['.rs'], shop: 'rust/examples/shop' },
    { slug: 'go', extensions: ['.go'], shop: 'go/examples/shop' },
];

const slugs = languages.map(({ slug }) => slug);

// The folders of `docs/` that aren't sections of the one tree.
export const oldTrees = [...slugs, 'shared'];

const parser = remark().use(remarkDirective);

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

// `markdown`, the page of the one tree at `file`, as `language` reads it: its blocks and spans without their markers and
// no other language's, its includes of this language's files and of files that every language shows, and its links to
// another language's page turned to this language's. Another language's include of a region that has a preview gives
// this language's include of that region the same preview.
export function render(markdown, language, file) {
    const { matter, body, edits } = plan(markdown, language, file);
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
function plan(markdown, language, file) {
    const matter = FRONT_MATTER.exec(markdown)?.[0] ?? '';
    const body = markdown.slice(matter.length);
    const tree = parse(body);
    const lines = new Lines(body);
    const edits = [];

    const previews = new Map();
    walk(tree, (node) => {
        const preview = isInclude(node) && PREVIEW.exec(node.attributes?.meta ?? '');
        if (preview) previews.set(includeTarget(node).region, preview[1]);
    });

    walk(tree, (node) => {
        const own = languageOf(node, body);
        if (own !== undefined) {
            if (own !== language || node.children.length === 0) {
                edits.push(node.type === 'containerDirective' ? lines.remove(node) : removeSpan(body, node));
                return 'skip';
            }
            edits.push(...(node.type === 'containerDirective' ? lines.unwrap(node) : unwrapSpan(node)));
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
        if (!isInclude(node)) return;
        const target = includeTarget(node);
        const sample = languageOfFile(target.path);
        if (sample !== undefined && sample !== language) {
            edits.push(lines.remove(node));
        } else if (previews.has(target.region) && !PREVIEW.test(node.attributes?.meta ?? '')) {
            const meta = [node.attributes?.meta, previews.get(target.region)].filter(Boolean).join(' ');
            edits.push(span(node, node, include(target.specifier, { ...node.attributes, meta })));
        }
        return 'skip';
    });

    return { matter, body, edits: edits.sort((a, b) => a.start - b.start) };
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

// A link from the page at `file` to another language's page, `docs/<language>/…` or `<page>.<language>.md`, as the
// link to the same page in `language`.
function localize(url, file, language) {
    if (!file || /^([a-z]+:|#|\/)/i.test(url)) return url;
    const [path, hash] = url.split(/(?=#)/);
    const target = resolve(dirname(file), path);
    if (!target.startsWith(`${docs}${sep}`)) return url;
    const [area, ...rest] = relative(docs, target).split(sep);
    let localized = slugs.includes(area) ? join(docs, language, ...rest) : target;
    const variant = /\.([a-z]+)\.md$/.exec(basename(localized));
    if (variant && slugs.includes(variant[1])) localized = localized.replace(/\.[a-z]+\.md$/, `.${language}.md`);
    if (localized === target) return url;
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
    return `::include[${specifier}]{${written.join(' ')}}`;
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
    const [area] = page.split('/');
    const candidates =
        area === 'shared'
            ? [`${page}.md`, `${page}/index.md`]
            : [
                  `${language}/${page}.md`,
                  `${language}/${page}/index.md`,
                  `${page}.${language}.md`,
                  `${page}.md`,
                  `${page}/index.${language}.md`,
                  `${page}/index.md`,
              ];
    return oldTrees.includes(area) && area !== 'shared'
        ? undefined
        : candidates.map((file) => join(docs, file)).find(isFile);
}

// Whether `file` is a page of the one tree, which each language renders.
export function isOneTree(file) {
    if (!file.startsWith(`${docs}/`)) return false;
    return !oldTrees.includes(file.slice(docs.length + 1).split('/')[0]);
}

export function isSeparator(item) {
    return item.length > 6 && item.startsWith('---') && item.endsWith('---');
}

export function meta(dir) {
    return JSON.parse(readFileSync(join(dir, 'meta.json'), 'utf8'));
}

// A section can move a page at a time. Read the shared sidebar first, then the pages still in the language tree.
function folders(path, language) {
    const local = join(docs, language, path);
    const dirs = !path || language === 'shared' ? [local] : [join(docs, path), local];
    return dirs.filter((dir) => isFile(join(dir, 'meta.json')));
}

// Each page that `language` has, `{ page, file }`, in the order of its sidebar. `shared` lists the shared pages.
export function pages(language) {
    const listed = [];
    const list = (path) => {
        for (const item of folders(path, language).flatMap((dir) => meta(dir).pages)) {
            if (isSeparator(item)) continue;
            const page = path ? `${path}/${item}` : item;
            if (folders(page, language).length) {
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

// What `language` reads of the page at `file`: a page of the one tree rendered for it, any other as written.
export function read(file, language) {
    const markdown = readFileSync(file, 'utf8');
    return isOneTree(file) ? render(markdown, language, file) : markdown;
}
