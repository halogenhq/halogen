import { Editor, type EditorOptions } from '@tiptap/vue-3';
import { shallowRef, watch, type ShallowRef } from 'vue';

// An editor takes extensions only when it starts, so it starts again, from what `options` then gives, as `restarts`
// changes. What `attributes` gives follows without one.
export function useTiptap(
    options: () => Partial<EditorOptions>,
    attributes: () => EditorOptions['editorProps'],
    restarts: () => unknown,
): ShallowRef<Editor | undefined> {
    const editor = shallowRef<Editor>();
    watch(
        restarts,
        (_, __, onCleanup) => {
            const started = new Editor({ ...options(), editorProps: attributes() });
            editor.value = started;
            onCleanup(() => started.destroy());
        },
        { immediate: true, flush: 'post' },
    );
    watch(attributes, (editorProps) => editor.value?.setOptions({ editorProps }), { flush: 'post' });
    return editor;
}
