// Writes each language's docs, with the shared pages, as Markdown files for its package: agents read them there, and
// `halogen:mcp` searches them, for the languages that `copies.json` gives a copy. Each page is what the language reads of
// it, and the samples that it includes are resolved by Fumadocs, as halogenhq.dev resolves them. `README.md` lists the
// pages, and `conformance/dev-mcp/search.json` says how `halogen:mcp` reads it and them.
import { mkdir, readFile, rm, writeFile } from 'node:fs/promises';
import { dirname, join } from 'node:path';

import { frontmatter } from 'fumadocs-core/content/md/frontmatter';
import { remarkInclude } from 'fumadocs-core/mdx-plugins/remark-include';
import { remarkLLMs } from 'fumadocs-core/mdx-plugins/remark-llms';
import { replaceSource } from 'fumadocs-core/mdx-plugins/stringifier';
import { toString } from 'mdast-util-to-string';
import { remark } from 'remark';
import remarkDirective from 'remark-directive';

import { docs, languages, meta, pages, parse, read, remarkPhpImports, repository, walk } from './docs-pages.mjs';

const copies = JSON.parse(await readFile(join(import.meta.dirname, 'copies.json'), 'utf8'));
const { targets } = copies.find(({ source }) => source === 'docs');

const samples = remark()
    .use(remarkDirective)
    .use(remarkInclude)
    .use(remarkPhpImports, { replaceSource })
    .use(remarkLLMs, { _data: true })
    .use(function () {
        this.compiler = (_tree, file) => file.data.markdown;
    });

// `markdown` with its headings as plain text, and its links to a file of one language to the page's one file here.
function plain(markdown) {
    const edits = [];
    walk(parse(markdown), (node) => {
        const { start, end } = node.position;
        const raw = markdown.slice(start.offset, end.offset);
        if (node.type === 'heading') {
            const text = toString(node).replace(/\s*\[#[^\]]+\]$/, '');
            edits.push({ start: start.offset, end: end.offset, text: `${'#'.repeat(node.depth)} ${text}` });
            return 'skip';
        }
        if ((node.type === 'link' || node.type === 'definition') && VARIANT.test(node.url)) {
            const at = raw.lastIndexOf(node.url);
            const url = node.url.replace(VARIANT, '.md$1');
            edits.push({ start: start.offset + at, end: start.offset + at + node.url.length, text: url });
        }
    });
    let out = markdown;
    for (const { start, end, text } of edits.toReversed()) out = out.slice(0, start) + text + out.slice(end);
    return out.trim();
}

const VARIANT = new RegExp(`^(?!\\w+:).*?\\.(?:${languages.map(({ slug }) => slug).join('|')})\\.md(#.*)?$`);

async function page({ page, file }, language) {
    const { data, content } = frontmatter(read(file, language));
    const body = plain(String(await samples.process({ path: file, value: content })));
    return { path: `${page}.md`, ...data, markdown: `# ${data.title}\n\n${data.description}\n\n${body}\n` };
}

function index(written, title) {
    const sections = Map.groupBy(written, ({ path }) => dirname(path));
    const lists = [...sections].map(([section, listed]) => {
        const links = listed.map(({ path, title, description }) => `- [${title}](${path}): ${description}`);
        return `## ${meta(join(docs, section)).title}\n\n${links.join('\n')}`;
    });
    return `# Halogen for Laravel ${title}\n\nThe docs of this version.\n\n${lists.join('\n\n')}\n`;
}

for (const { slug, title } of languages.filter(({ slug }) => targets[slug])) {
    const target = join(repository, targets[slug]);
    const listed = [...pages(slug), ...pages('shared')];
    const written = await Promise.all(listed.map((entry) => page(entry, slug)));
    await rm(target, { recursive: true, force: true });
    for (const { path, markdown } of [{ path: 'README.md', markdown: index(written, title) }, ...written]) {
        await mkdir(dirname(join(target, path)), { recursive: true });
        await writeFile(join(target, path), markdown);
    }
}
