import { Editor, type EditorOptions } from '@tiptap/core';
import { untrack } from 'svelte';

// Mounted in the element that `hold` is attached to. An editor takes extensions only when it starts, so it starts
// again, from what `options` then gives, as `restarts` changes. What `attributes` gives follows without one.
export function useTiptap(
    options: () => Partial<EditorOptions>,
    attributes: () => EditorOptions['editorProps'],
    restarts: () => unknown,
) {
    let editor = $state.raw<Editor>();

    $effect(() => editor?.setOptions({ editorProps: attributes() }));
    return {
        get current() {
            return editor;
        },
        hold(element: HTMLElement) {
            restarts();
            return untrack(() => {
                const started = new Editor({ ...options(), element, editorProps: attributes() });
                editor = started;
                return () => started.destroy();
            });
        },
    };
}
