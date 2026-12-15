import DOMPurify from 'dompurify';
import { marked } from 'marked';
import { useMemo, type ReactNode } from 'react';

// A field's value comes from the database as it was written, so DOMPurify sanitizes a rich editor's HTML as well as the
// HTML that marked renders. A chunk of its own.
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
