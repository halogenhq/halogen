// Writes each language's docs, with the shared pages, as the one file that its `halogen:mcp` searches and reads. The
// samples that a page includes are resolved by Fumadocs, as halogenhq.dev resolves them.
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { dirname, join } from 'node:path';

import { frontmatter } from 'fumadocs-core/content/md/frontmatter';
import { remarkInclude } from 'fumadocs-core/mdx-plugins/remark-include';
import { remarkLLMs } from 'fumadocs-core/mdx-plugins/remark-llms';
import { toString } from 'mdast-util-to-string';
import { remark } from 'remark';
import remarkDirective from 'remark-directive';

const root = join(import.meta.dirname, '../docs');
const copies = {
    rust: 'rust/halogen/resources/dev-mcp/docs.json',
    go: 'go/internal/devmcp/resources/docs.json',
};

const parser = remark().use(remarkDirective);
const samples = remark()
    .use(remarkDirective)
    .use(remarkInclude)
    .use(remarkLLMs, { _data: true })
    .use(function () {
        this.compiler = (_tree, file) => file.data.markdown;
    });

// The site's order, which `meta.json` gives, without its separators.
async function paths(section) {
    const { pages } = JSON.parse(await readFile(join(root, section, 'meta.json'), 'utf8'));
    const listed = [];
    for (const page of pages.filter((page) => !page.startsWith('---'))) {
        const path = `${section}/${page}`;
        const nested = await readFile(join(root, path, 'meta.json'), 'utf8').catch(() => null);
        listed.push(...(nested === null ? [path] : await paths(path)));
    }
    return listed;
}

function sections(markdown, { title, description }) {
    const headings = parser.parse(markdown).children.filter((node) => node.type === 'heading');
    const starts = headings.map((node) => node.position.start.offset);
    const introduction = `${description}\n\n${markdown.slice(0, starts[0])}`.trim();
    return [
        { depth: 1, heading: title, markdown: introduction },
        ...headings.map((node, index) => ({
            depth: node.depth,
            heading: toString(node).replace(/\s*\[#[^\]]+\]$/, ''),
            markdown: markdown.slice(node.position.end.offset, starts[index + 1]).trim(),
        })),
    ];
}

async function read(path, language) {
    const file = join(root, `${path}.md`);
    const { data, content } = frontmatter(await readFile(file, 'utf8'));
    return {
        page: path.replace(`${language}/`, '').replace(/\/index$/, ''),
        title: data.title,
        sections: sections(String(await samples.process({ path: file, value: content })), data),
    };
}

for (const [language, copy] of Object.entries(copies)) {
    const listed = [...(await paths(language)), ...(await paths('shared'))];
    const pages = await Promise.all(listed.map((path) => read(path, language)));
    const target = join(import.meta.dirname, '..', copy);
    await mkdir(dirname(target), { recursive: true });
    await writeFile(target, `${JSON.stringify({ pages }, null, 1)}\n`);
}
