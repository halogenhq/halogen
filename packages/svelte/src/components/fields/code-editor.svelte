<script module lang="ts">
    import { EditorState, type Extension } from '@codemirror/state';
    import { EditorView } from '@codemirror/view';

    function editable(readOnly: boolean): Extension {
        return [EditorView.editable.of(!readOnly), EditorState.readOnly.of(readOnly)];
    }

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
</script>

<script lang="ts">
    import { json } from '@codemirror/lang-json';
    import { Compartment } from '@codemirror/state';
    import { lineNumbers } from '@codemirror/view';
    import { cspNonce, errorId, type CodeEditor, type FieldProps } from '@halogenhq/core';
    import { minimalSetup } from 'codemirror';
    import { untrack } from 'svelte';
    import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
    import { Field, FieldError } from '@/components/ui/field';
    import { InputGroup } from '@/components/ui/input-group';
    import { codeHighlighting } from '@/lib/code-highlight';

    // The server shows a JSON column's value as indented text, and parses the text back.
    let { id, component, value, error, disabled, onChange, onBlur, ariaDescribedBy }: FieldProps<CodeEditor> = $props();
    const text = $derived(typeof value === 'string' ? value : '');
    const access = new Compartment();
    const attributes = new Compartment();
    const allowed = $derived(editable(disabled || !!component.readOnly));
    const named = $derived(
        EditorView.contentAttributes.of({
            id,
            // The group draws the focus and the invalid ring of the control in this slot.
            'data-slot': 'input-group-control',
            'aria-label': component.label,
            ...(ariaDescribedBy && { 'aria-describedby': ariaDescribedBy }),
            ...(error && { 'aria-invalid': 'true' }),
        }),
    );

    // Built once: the effects below follow the props that change.
    let view: EditorView | undefined;
    const start = (host: HTMLElement) =>
        untrack(() => {
            const started = new EditorView({
                parent: host,
                state: EditorState.create({
                    doc: text,
                    extensions: [
                        minimalSetup,
                        lineNumbers(),
                        component.language === 'json' ? json() : [],
                        EditorView.lineWrapping,
                        EditorView.cspNonce.of(cspNonce ?? ''),
                        attributes.of(named),
                        access.of(allowed),
                        EditorView.updateListener.of((update) => {
                            if (!update.docChanged) return;
                            const code = update.state.doc.toString();
                            onChange(code === '' && component.nullable ? null : code);
                        }),
                        EditorView.domEventHandlers({ blur: () => onBlur?.() }),
                        theme,
                        codeHighlighting,
                    ],
                }),
            });
            view = started;
            return () => started.destroy();
        });

    // A value that the editor didn't write, such as a reset one, replaces its text.
    $effect(() => {
        const next = text;
        if (view && view.state.doc.toString() !== next) {
            view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: next } });
        }
    });
    $effect(() => view?.dispatch({ effects: [access.reconfigure(allowed), attributes.reconfigure(named)] }));
</script>

<Field data-invalid={!!error} data-disabled={disabled || undefined}>
    <FieldHeading {id} {component} />
    <InputGroup aria-disabled={disabled || undefined} class={disabled ? 'h-auto opacity-50' : 'h-auto'}>
        <div {@attach start} class="min-h-32 w-full min-w-0 text-sm"></div>
    </InputGroup>
    <FieldHelperText {id} {component} {value} />
    {#if error}<FieldError id={errorId(id)}>{error}</FieldError>{/if}
</Field>
