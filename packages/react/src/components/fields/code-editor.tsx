import { cspNonce, errorId, type CodeEditor, type FieldProps } from '@halogenhq/core';
import { json } from '@codemirror/lang-json';
import { Compartment, EditorState, type Extension } from '@codemirror/state';
import { EditorView, lineNumbers } from '@codemirror/view';
import { minimalSetup } from 'codemirror';
import { useEffect, useRef } from 'react';
import { controlState } from '@/components/fields/control-state';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { Field, FieldError } from '@/components/ui/field';
import { cn } from '@/lib/cn';
import { codeHighlighting } from '@/lib/code-highlight';

/**
 * An editor of code on CodeMirror, which numbers its lines and highlights its `language`, and writes the text as it is
 * typed, or `null` when a nullable column's editor is empty. On a JSON column, the server shows the column's JSON as
 * indented text and parses the text back. The form renderer loads it in a chunk of its own on first use.
 */
export function CodeEditorField(props: FieldProps<CodeEditor>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { label, language, nullable } = component;
    const readOnly = disabled || !!component.readOnly;
    const text = typeof value === 'string' ? value : '';
    const host = useRef<HTMLDivElement>(null);
    const view = useRef<EditorView | null>(null);
    const access = useRef(new Compartment());
    const attributes = useRef(new Compartment());
    const latest = useRef({ onChange, onBlur, nullable });
    latest.current = { onChange, onBlur, nullable };
    const contentAttributes = (): Extension =>
        EditorView.contentAttributes.of({
            id,
            'aria-label': label,
            ...(ariaDescribedBy && { 'aria-describedby': ariaDescribedBy }),
            ...(error && { 'aria-invalid': 'true' }),
        });

    useEffect(() => {
        const editor = new EditorView({
            parent: host.current!,
            state: EditorState.create({
                doc: text,
                extensions: [
                    minimalSetup,
                    lineNumbers(),
                    language === 'json' ? json() : [],
                    EditorView.lineWrapping,
                    EditorView.cspNonce.of(cspNonce ?? ''),
                    attributes.current.of(contentAttributes()),
                    access.current.of(editable(readOnly)),
                    EditorView.updateListener.of((update) => {
                        if (!update.docChanged) return;
                        const code = update.state.doc.toString();
                        latest.current.onChange(code === '' && latest.current.nullable ? null : code);
                    }),
                    EditorView.domEventHandlers({ blur: () => latest.current.onBlur?.() }),
                    theme,
                    codeHighlighting,
                ],
            }),
        });
        view.current = editor;
        return () => {
            editor.destroy();
            view.current = null;
        };
        // The editor is built once, and the effects below follow the props that change.
    }, []);

    // A value that the editor didn't write, such as a reset one, replaces its text.
    useEffect(() => {
        const editor = view.current;
        if (editor && editor.state.doc.toString() !== text) {
            editor.dispatch({ changes: { from: 0, to: editor.state.doc.length, insert: text } });
        }
    }, [text]);

    useEffect(() => {
        view.current?.dispatch({
            effects: [
                access.current.reconfigure(editable(readOnly)),
                attributes.current.reconfigure(contentAttributes()),
            ],
        });
    }, [readOnly, id, label, ariaDescribedBy, error]);

    return (
        <Field data-invalid={!!error}>
            <FieldHeading component={component} id={id} />
            <div
                ref={host}
                className={cn(
                    'min-h-32 overflow-hidden rounded-lg border border-input bg-transparent text-sm focus-within:border-ring focus-within:ring-1 focus-within:ring-ring data-[invalid=true]:border-danger',
                    controlState({ readOnly: component.readOnly, disabled }),
                )}
                data-invalid={!!error}
            />
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}

function editable(readOnly: boolean): Extension {
    return [EditorView.editable.of(!readOnly), EditorState.readOnly.of(readOnly)];
}

/** The design tokens' type and colors for the editor, in light and dark alike. */
const theme = EditorView.theme({
    '&': { backgroundColor: 'transparent', color: 'var(--color-foreground)' },
    '&.cm-focused': { outline: 'none' },
    '.cm-content': { fontFamily: 'var(--font-mono)', minHeight: '8rem', padding: '0.5rem 0' },
    '.cm-gutters': {
        backgroundColor: 'transparent',
        color: 'var(--color-muted-foreground)',
        borderInlineEnd: '1px solid var(--color-border)',
        fontFamily: 'var(--font-mono)',
    },
    '.cm-cursor': { borderLeftColor: 'var(--color-foreground)' },
});
