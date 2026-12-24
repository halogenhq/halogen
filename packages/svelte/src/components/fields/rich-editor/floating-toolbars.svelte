<script lang="ts">
    import type { RichEditorTool } from '@halogenhq/core';
    import type { Editor } from '@tiptap/core';
    import FloatingToolbar from './floating-toolbar.svelte';

    // The innermost one shows where two nodes nest, such as a paragraph in a table.
    let {
        editor,
        toolbars,
        container,
    }: {
        editor: Editor;
        toolbars: Record<string, RichEditorTool[]>;
        container: HTMLElement | undefined;
    } = $props();
    const nodes = $derived(Object.keys(toolbars));
</script>

{#each nodes as node (node)}
    <FloatingToolbar {editor} {node} {nodes} tools={toolbars[node]} {container} />
{/each}
