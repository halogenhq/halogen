<script setup lang="ts">
import type { RichEditorTool } from '@halogenhq/core';
import { LINK_PROMPT, RICH_TEXT_TOOLS } from '@halogenhq/core/rich-editor';
import { ToolbarButton } from '@ui-sdk/vue/toolbar';
import { computed } from 'vue';
import ToolButton, { toolClass } from '@/components/fields/tool-button.vue';
import { NameTip } from '@/components/patterns/tip';
import { useTranslator } from '@/lib/i18n';
import ColorItems from './color-items.vue';
import InsertItems from './insert-items.vue';
import { TOOL_ICONS } from './tool-icons';
import ToolbarMenu from './toolbar-menu.vue';
import { useTools } from './tools';

const { tool } = defineProps<{ tool: RichEditorTool }>();
const t = useTranslator();
const tools = useTools();
const definition = computed(() => RICH_TEXT_TOOLS[tool]);
const label = computed(() => t(definition.value.label));
const state = computed(() => tools.states[tool] ?? { active: false, available: true });

function run() {
    if (tool === 'attachFiles') tools.attach();
    else definition.value.run?.(tools.editor);
}
</script>

<template>
    <ToolbarMenu
        v-if="tool === 'textColor'"
        :name="label"
        :data-active="tools.states.textColor?.active || undefined"
        class="data-active:bg-accent"
    >
        <template #trigger><component :is="TOOL_ICONS[tool]" aria-hidden="true" /></template>
        <ColorItems />
    </ToolbarMenu>
    <ToolbarMenu v-else-if="tool === 'customBlocks' || tool === 'mergeTags'" :name="label">
        <template #trigger><component :is="TOOL_ICONS[tool]" aria-hidden="true" /></template>
        <InsertItems :tool="tool" />
    </ToolbarMenu>
    <NameTip v-else-if="tool === 'link'" :name="label">
        <template #render="{ props, children }">
            <ToolbarButton
                v-bind="props"
                :aria-pressed="state.active"
                aria-haspopup="dialog"
                :class="toolClass"
                @mousedown.prevent
                @click="(event: MouseEvent) => tools.ask(LINK_PROMPT, event.currentTarget as HTMLElement)"
            >
                <component :is="children" />
            </ToolbarButton>
        </template>
        <component :is="TOOL_ICONS[tool]" aria-hidden="true" />
    </NameTip>
    <ToolButton
        v-else
        :label="label"
        :keys="definition.keys"
        :pressed="definition.isActive ? state.active : undefined"
        :unavailable="!state.available"
        @run="run"
    >
        <component :is="TOOL_ICONS[tool]" aria-hidden="true" />
    </ToolButton>
</template>
