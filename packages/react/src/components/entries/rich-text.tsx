import DOMPurify from 'dompurify';
import { marked } from 'marked';
import { useMemo, type ReactNode } from 'react';

/**
 * Hands `children` the HTML of `source`: Markdown that marked renders, or HTML as a rich editor wrote it, sanitized
 * with DOMPurify in either case, since a field's value comes from the database as it was written, as the Markdown
 * editor's preview sanitizes it. The View page loads it in a chunk of its own on first use.
 */
export function RichText({
    source,
    markdown,
    children,
}: {
    source: string;
    markdown: boolean;
    children: (html: string) => ReactNode;
}) {
    const html = useMemo(
        () => DOMPurify.sanitize(markdown ? marked.parse(source, { async: false, gfm: true }) : source),
        [source, markdown],
    );
    return children(html);
}
