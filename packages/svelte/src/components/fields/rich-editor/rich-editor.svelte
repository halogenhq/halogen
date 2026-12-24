<script lang="ts">
    import { loadEditorExtensions } from '@halogenhq/core/rich-editor';
    import type { AnyExtension } from '@tiptap/core';
    import { getContext, untrack } from 'svelte';
    import { PARTS_LOADING } from '@/lib/lazy';
    import EditorField from './editor-field.svelte';
    import type { RichEditorProps } from './props';

    // The extensions that the host registers load first, under the field's `Suspense`.
    let props: RichEditorProps = $props();
    const names = untrack(() => props.component.extensions ?? []);
    const wait = getContext<(() => () => void) | undefined>(PARTS_LOADING);
    let registered = $state.raw<AnyExtension[] | undefined>(names.length > 0 ? undefined : []);

    $effect(() => {
        if (names.length === 0) return;
        let isShown = true;
        const done = untrack(() => wait?.());
        void loadEditorExtensions(names).then((loaded) => {
            if (!isShown) return;
            registered = loaded;
            done?.();
        });
        return () => {
            isShown = false;
            if (!untrack(() => registered)) done?.();
        };
    });
</script>

{#if registered}<EditorField {...props} {registered} />{/if}
