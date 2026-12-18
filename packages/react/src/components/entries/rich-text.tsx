import { renderAnswer, renderMarkdown } from '@halogenhq/core/markdown';
import { useMemo, type ReactNode } from 'react';
import { usePanel } from '@/lib/panel-context';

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

// What the assistant wrote, drawn as its answers are: no image, no HTML and no link out of the panel.
export function AnswerText({ source }: { source: string }) {
    const { path } = usePanel();
    const html = useMemo(() => renderAnswer(source, path), [source, path]);
    return <div className="rich-content" dangerouslySetInnerHTML={{ __html: html }} />;
}
