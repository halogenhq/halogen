import { cspNonce, type CodeEntry } from '@halogenhq/core';
import { json } from '@codemirror/lang-json';
import { EditorState } from '@codemirror/state';
import { EditorView } from '@codemirror/view';
import { minimalSetup } from 'codemirror';
import { useEffect, useRef } from 'react';
import { codeHighlighting } from '@/lib/code-highlight';

// A text value shows as it is, and any other JSON indented. A chunk of its own, with the CodeMirror that the code
// editor runs.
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
    return <div ref={host} dir="ltr" className="min-w-0 overflow-hidden rounded-lg border bg-muted/40 text-sm" />;
}

const theme = EditorView.theme({
    '&': { backgroundColor: 'transparent', color: 'var(--color-foreground)' },
    '&.cm-focused': { outline: 'none' },
    '.cm-content': { fontFamily: 'var(--font-mono)', padding: '0.5rem 0' },
});
