import { renderAnswer, renderMarkdown } from '@halogenhq/core/markdown';
import { withStoredBlocks } from '@halogenhq/core/rich-content';
import { useEffect, useMemo, useState, type ReactNode } from 'react';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

// A chunk of its own, with core's Markdown.
export function RichText({
    source,
    markdown,
    blocksUrl,
    children,
}: {
    source: string;
    markdown: boolean;
    // The server previews the text's custom blocks under it.
    blocksUrl?: string;
    children: (html: string) => ReactNode;
}) {
    const html = useMemo(() => renderMarkdown(source, { markdown }), [source, markdown]);
    const failed = useTranslator()('forms.fields.editor.block_failed');
    const [drawn, setDrawn] = useState<{ html: string; withBlocks: string }>();
    useEffect(() => {
        if (!blocksUrl) return;
        let current = true;
        void withStoredBlocks(blocksUrl, html, failed).then((withBlocks) => current && setDrawn({ html, withBlocks }));
        return () => {
            current = false;
        };
    }, [blocksUrl, html, failed]);
    return children(drawn?.html === html ? drawn.withBlocks : html);
}

// What the assistant wrote, drawn as its answers are: no image, no HTML and no link out of the panel.
export function AnswerText({ source }: { source: string }) {
    const { path } = usePanel();
    const html = useMemo(() => renderAnswer(source, path), [source, path]);
    return <div className="rich-content" dangerouslySetInnerHTML={{ __html: html }} />;
}
