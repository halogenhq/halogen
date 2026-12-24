<script setup lang="ts">
import type { ToolbarButtonGroup } from '@halogenhq/core';
import { ChevronDownIcon } from '@lucide/vue';
import { computed } from 'vue';
import Icon from '@/components/icon.vue';
import MenuTool from './menu-tool.vue';
import { TOOL_ICONS } from './tool-icons';
import ToolbarMenu from './toolbar-menu.vue';
import { useTools } from './tools';

// The trigger shows the dropdown's fixed icon, or the icon of its tool that is on where the cursor is, or else of its
// first tool.
const { group } = defineProps<{ group: ToolbarButtonGroup }>();
const tools = useTools();
const shown = computed(() => group.tools.find((tool) => tools.states[tool]?.active) ?? group.tools[0]);
</script>

<template>
    <ToolbarMenu
        :name="group.label"
        class="gap-0.5 px-1.5"
        :content-class="group.textualButtons ? 'min-w-48' : 'grid min-w-0 grid-cols-4 gap-0.5'"
    >
        <template #trigger>
            <Icon v-if="group.icon" :name="group.icon" aria-hidden="true" />
            <component :is="TOOL_ICONS[shown]" v-else aria-hidden="true" />
            <ChevronDownIcon aria-hidden="true" class="size-3 text-muted-foreground" />
        </template>
        <template #default="{ opener }">
            <MenuTool
                v-for="tool in group.tools"
                :key="tool"
                :tool="tool"
                :textual="!!group.textualButtons"
                :opener="opener"
            />
        </template>
    </ToolbarMenu>
</template>
