import { renderMarkdown } from '@halogenhq/core/markdown';
import { useMemo, type ReactNode } from 'react';

// A chunk of its own, with core's Markdown.
export function RichText({
    source,
    markdown,
    children,
}: {
    source: string;
    markdown: boolean;
    children: (html: string) => ReactNode;
}) {
    const html = useMemo(() => renderMarkdown(source, { markdown }), [source, markdown]);
    return children(html);
}
