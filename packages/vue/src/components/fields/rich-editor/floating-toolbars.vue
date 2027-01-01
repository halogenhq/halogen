<script setup lang="ts">
import type { RichEditorTool } from '@halogenhq/core';
import { floatingAnchor, floatingNode, floatingOptions, nodeLabel } from '@halogenhq/core/rich-editor';
import type { Editor } from '@tiptap/vue-3';
import { BubbleMenu } from '@tiptap/vue-3/menus';
import { Toolbar } from '@ui-sdk/vue/toolbar';
import { computed } from 'vue';
import { SharedTips } from '@/components/patterns/tip';
import { body } from '@/lib/body';
import { useTranslator } from '@/lib/i18n';
import AltTextTool from './alt-text-tool.vue';
import CaptionTool from './caption-tool.vue';
import ToolbarTool from './toolbar-tool.vue';

// The innermost one shows where two nodes nest, such as a paragraph in a table. They render into `container`, outside
// the editor's clipped box.
const { editor, toolbars, container } = defineProps<{
    editor: Editor;
    toolbars: Record<string, RichEditorTool[]>;
    container: HTMLElement | null;
}>();
const t = useTranslator();
const nodes = computed(() => Object.keys(toolbars));
</script>

<template>
    <BubbleMenu
        v-for="node in nodes"
        :key="node"
        :editor="editor"
        :plugin-key="`halogenFloatingToolbar-${node}`"
        :append-to="() => container ?? body!"
        :should-show="({ editor }) => editor.isEditable && floatingNode(editor, nodes)?.name === node"
        :get-referenced-virtual-element="() => floatingAnchor(editor, nodes)"
        :options="floatingOptions(editor, () => container, node)"
        class="z-20"
    >
        <SharedTips>
            <Toolbar
                :aria-label="t('forms.fields.editor.floating_toolbar', { node: nodeLabel(node, t) })"
                class="flex items-center gap-0.5 rounded-lg border border-border bg-popover p-1 shadow-md"
            >
                <ToolbarTool v-for="tool in toolbars[node]" :key="tool" :tool="tool" />
                <template v-if="node === 'image'">
                    <AltTextTool />
                    <CaptionTool />
                </template>
            </Toolbar>
        </SharedTips>
    </BubbleMenu>
</template>
