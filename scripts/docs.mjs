// Writes each language's docs, with the shared pages, as the one file that its `halogen:mcp` searches and reads, for the
// languages that `copies.json` gives one. Each page is what the language reads of it, and the samples that it includes
// are resolved by Fumadocs, as halogenhq.dev resolves them.
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { dirname, join } from 'node:path';

import { frontmatter } from 'fumadocs-core/content/md/frontmatter';
import { remarkInclude } from 'fumadocs-core/mdx-plugins/remark-include';
import { remarkLLMs } from 'fumadocs-core/mdx-plugins/remark-llms';
import { replaceSource } from 'fumadocs-core/mdx-plugins/stringifier';
import { toString } from 'mdast-util-to-string';
import { remark } from 'remark';
import remarkDirective from 'remark-directive';

import { languages, pages, parse, read, remarkPhpImports, repository } from './docs-pages.mjs';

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

function sections(markdown, { title, description }) {
    const headings = parse(markdown).children.filter((node) => node.type === 'heading');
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

async function page({ page, file }, language) {
    const { data, content } = frontmatter(read(file, language));
    return {
        page: page.replace(/\/index$/, ''),
        title: data.title,
        sections: sections(String(await samples.process({ path: file, value: content })), data),
    };
}

for (const { slug } of languages.filter(({ slug }) => targets[slug])) {
    const listed = [...pages(slug), ...pages('shared')];
    const target = join(repository, targets[slug]);
    await mkdir(dirname(target), { recursive: true });
    await writeFile(
        target,
        `${JSON.stringify({ pages: await Promise.all(listed.map((entry) => page(entry, slug))) }, null, 1)}\n`,
    );
}
