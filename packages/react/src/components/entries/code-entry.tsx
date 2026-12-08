import { cspNonce, type CodeEntry } from '@halogenhq/core';
import { json } from '@codemirror/lang-json';
import { EditorState } from '@codemirror/state';
import { EditorView } from '@codemirror/view';
import { minimalSetup } from 'codemirror';
import { useEffect, useRef } from 'react';
import { codeHighlighting } from '@/lib/code-highlight';

/**
 * The value as code in the panel's monospace font, highlighted as its `language` by the same CodeMirror that the code
 * editor runs, read-only: a text value as it is, and any other JSON indented. The entry renderer loads it in a chunk
 * of its own on first use. Without a value it shows its `placeholder`, or a dash.
 */
export function CodeEntryContent({ component, value }: { component: CodeEntry; value: unknown }) {
    const host = useRef<HTMLDivElement>(null);
    const code =
        value === null || value === undefined ? '' : typeof value === 'string' ? value : JSON.stringify(value, null, 2);

    useEffect(() => {
        if (!code) return;
        const view = new EditorView({
            parent: host.current!,
            state: EditorState.create({
                doc: code,
                extensions: [
                    minimalSetup,
                    component.language === 'json' ? json() : [],
                    EditorView.lineWrapping,
                    EditorView.editable.of(false),
                    EditorState.readOnly.of(true),
                    EditorView.cspNonce.of(cspNonce ?? ''),
                    EditorView.contentAttributes.of({ 'aria-label': component.label }),
                    theme,
                    codeHighlighting,
                ],
            }),
        });
        return () => view.destroy();
    }, [code, component.language, component.label]);

    if (!code) return <p className="text-sm text-muted-foreground">{component.placeholder ?? '—'}</p>;
    return <div ref={host} className="min-w-0 overflow-hidden rounded-lg border bg-muted/40 text-sm" />;
}

/** The design tokens' type and colors for the code, in light and dark alike. */
const theme = EditorView.theme({
    '&': { backgroundColor: 'transparent', color: 'var(--color-foreground)' },
    '&.cm-focused': { outline: 'none' },
    '.cm-content': { fontFamily: 'var(--font-mono)', padding: '0.5rem 0' },
});
