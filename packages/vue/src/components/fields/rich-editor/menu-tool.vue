<script lang="ts">
// A cell of the dropdown's grid, which shows its tool's icon alone.
const CELL =
    "flex size-8 cursor-default items-center justify-center rounded-md outline-hidden select-none data-checked:bg-muted data-checked:text-foreground data-disabled:pointer-events-none data-disabled:opacity-50 data-[highlighted]:bg-muted [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4";
</script>

<script setup lang="ts">
import type { RichEditorTool } from '@halogenhq/core';
import { LINK_PROMPT, RICH_TEXT_TOOLS } from '@halogenhq/core/rich-editor';
import { MenuCheckboxItem } from '@ui-sdk/vue/menu';
import { computed } from 'vue';
import { NameTip } from '@/components/patterns/tip';
import { DropdownMenuCheckboxItem, DropdownMenuItem } from '@/components/ui/dropdown-menu';
import { useTranslator } from '@/lib/i18n';
import ColorItems from './color-items.vue';
import InsertItems from './insert-items.vue';
import { TOOL_ICONS } from './tool-icons';
import { useTools } from './tools';

// With its label beside its icon when `textual`, or else as an icon named for assistive technology and on hover.
const { tool, opener } = defineProps<{
    tool: RichEditorTool;
    textual: boolean;
    // Where the link's popover opens.
    opener: () => HTMLElement | null;
}>();
const t = useTranslator();
const tools = useTools();
const definition = computed(() => RICH_TEXT_TOOLS[tool]);
const label = computed(() => t(definition.value.label));
const state = computed(() => tools.states[tool] ?? { active: false, available: true });
const isToggle = computed(() => !!definition.value.isActive && tool !== 'link');

function select() {
    if (tool === 'attachFiles') return tools.attach();
    if (tool !== 'link') return definition.value.run?.(tools.editor);
    const anchor = opener();
    if (anchor) tools.ask(LINK_PROMPT, anchor);
}
</script>

<template>
    <ColorItems v-if="tool === 'textColor'" />
    <InsertItems v-else-if="tool === 'customBlocks' || tool === 'mergeTags'" :tool="tool" />
    <template v-else-if="textual">
        <DropdownMenuCheckboxItem
            v-if="isToggle"
            :value="tool"
            :checked="state.active"
            :disabled="!state.available"
            close-on-select
            @checked-change="select"
        >
            <component :is="TOOL_ICONS[tool]" aria-hidden="true" />{{ label }}
        </DropdownMenuCheckboxItem>
        <DropdownMenuItem v-else :disabled="!state.available" @select="select">
            <component :is="TOOL_ICONS[tool]" aria-hidden="true" />{{ label }}
        </DropdownMenuItem>
    </template>
    <NameTip v-else :name="label" :keys="definition.keys">
        <template #render="{ props, children }">
            <MenuCheckboxItem
                v-if="isToggle"
                v-bind="props"
                :value="tool"
                :checked="state.active"
                :disabled="!state.available"
                close-on-select
                :class="CELL"
                @checked-change="select"
            >
                <component :is="children" />
            </MenuCheckboxItem>
            <DropdownMenuItem v-else v-bind="props" :disabled="!state.available" :class="CELL" @select="select">
                <component :is="children" />
            </DropdownMenuItem>
        </template>
        <component :is="TOOL_ICONS[tool]" aria-hidden="true" />
    </NameTip>
</template>
