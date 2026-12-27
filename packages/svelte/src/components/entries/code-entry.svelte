<script module lang="ts">
    import { EditorView } from '@codemirror/view';

    const theme = EditorView.theme({
        '&': { backgroundColor: 'transparent', color: 'var(--color-foreground)' },
        '&.cm-focused': { outline: 'none' },
        '.cm-content': { fontFamily: 'var(--font-mono)', padding: '0.5rem 0' },
    });
</script>

<script lang="ts">
    import { json } from '@codemirror/lang-json';
    import { EditorState } from '@codemirror/state';
    import { cspNonce, type CodeEntry } from '@halogenhq/core';
    import { minimalSetup } from 'codemirror';
    import { codeHighlighting } from '@/lib/code-highlight';

    // A text value shows as it is, and any other JSON indented. A chunk of its own, with the CodeMirror that the code
    // editor runs.
    let { component, value }: { component: CodeEntry; value: unknown } = $props();
    const code = $derived.by(() => {
        if (value === null || value === undefined) return '';
        return typeof value === 'string' ? value : JSON.stringify(value, null, 2);
    });
    const label = $derived(component.label);
    const isJson = $derived(component.language === 'json');

    function codeView(host: HTMLElement) {
        const view = new EditorView({
            parent: host,
            state: EditorState.create({
                doc: code,
                extensions: [
                    minimalSetup,
                    isJson ? json() : [],
                    EditorView.lineWrapping,
                    EditorView.editable.of(false),
                    EditorState.readOnly.of(true),
                    EditorView.cspNonce.of(cspNonce ?? ''),
                    EditorView.contentAttributes.of({ 'aria-label': label }),
                    theme,
                    codeHighlighting,
                ],
            }),
        });
        return () => view.destroy();
    }
</script>

{#if code}
    <div dir="ltr" class="min-w-0 overflow-hidden rounded-lg border bg-muted/40 text-sm" {@attach codeView}></div>
{:else}
    <p class="text-sm text-muted-foreground">{component.placeholder ?? '—'}</p>
{/if}
