<script lang="ts">
    import type { RichEditorTool } from '@halogenhq/core';
    import { floatingAnchor, floatingNode, floatingOptions, nodeLabel } from '@halogenhq/core/rich-editor';
    import type { Editor } from '@tiptap/core';
    import { BubbleMenuPlugin } from '@tiptap/extension-bubble-menu';
    import { Toolbar } from '@ui-sdk/svelte/toolbar';
    import { SharedTips } from '@/components/patterns/tip';
    import { body } from '@/lib/body';
    import { useTranslator } from '@/lib/i18n';
    import AltTextTool from './alt-text-tool.svelte';
    import CaptionTool from './caption-tool.svelte';
    import ToolbarTool from './toolbar-tool.svelte';

    let {
        editor,
        node,
        nodes,
        tools,
        container,
    }: {
        editor: Editor;
        node: string;
        // Those of the field's floating toolbars.
        nodes: string[];
        tools: RichEditorTool[];
        // Holds it, outside the editor's clipped box.
        container: HTMLElement | undefined;
    } = $props();
    const t = useTranslator();

    // The plugin moves the element to `container` as it shows it.
    function float(element: HTMLElement) {
        const from = editor;
        const key = `halogenFloatingToolbar-${node}`;
        const shown = nodes;
        const holder = container ?? body!;
        element.remove();
        from.registerPlugin(
            BubbleMenuPlugin({
                editor: from,
                element,
                pluginKey: key,
                appendTo: holder,
                shouldShow: ({ editor }) => editor.isEditable && floatingNode(editor, shown)?.name === node,
                getReferencedVirtualElement: () => floatingAnchor(from, shown),
                options: floatingOptions(from, () => holder, node),
            }),
        );
        return () => {
            if (!from.isDestroyed) from.unregisterPlugin(key);
            element.remove();
        };
    }
</script>

<div {@attach float} class="invisible absolute z-20">
    <SharedTips>
        <Toolbar
            aria-label={t('forms.fields.editor.floating_toolbar', { node: nodeLabel(node, t) })}
            class="flex items-center gap-0.5 rounded-lg border border-border bg-popover p-1 shadow-md"
        >
            {#each tools as tool (tool)}<ToolbarTool {tool} />{/each}
            {#if node === 'image'}<AltTextTool /><CaptionTool />{/if}
        </Toolbar>
    </SharedTips>
</div>
