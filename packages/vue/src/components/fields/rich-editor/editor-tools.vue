<script setup lang="ts">
import type { RichEditorToolbarItem } from '@halogenhq/core';
import { groupKey, isToolGroup, itemKey } from '@halogenhq/core/rich-editor';
import { EllipsisIcon } from '@lucide/vue';
import { Toolbar, ToolbarSeparator } from '@ui-sdk/vue/toolbar';
import { computed, useTemplateRef, watch, type ComponentPublicInstance } from 'vue';
import { SharedTips } from '@/components/patterns/tip';
import { DropdownMenuGroup, DropdownMenuLabel, DropdownMenuSeparator } from '@/components/ui/dropdown-menu';
import { InputGroupAddon } from '@/components/ui/input-group';
import { cn } from '@/lib/cn';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';
import MenuTool from './menu-tool.vue';
import ToolbarDropdown from './toolbar-dropdown.vue';
import ToolbarMenu from './toolbar-menu.vue';
import ToolbarTool from './toolbar-tool.vue';
import { useFittingTools } from './use-fitting-tools';

// A group that doesn't fit the toolbar's width moves into the overflow menu at its end, with every group after it, and
// where the first one doesn't, it keeps the tools that do. A `sticky` toolbar stays below the page's sticky layers (`--sticky-offset`) while the editor is in view.
const { groups, sticky } = defineProps<{ groups: RichEditorToolbarItem[][]; label: string; sticky: boolean }>();
const t = useTranslator();
const toolbar = useTemplateRef<ComponentPublicInstance>('toolbar');
const bar = computed(() => elementOf(toolbar.value));
const { visible, tools } = useFittingTools(
    () => bar.value,
    () => groups.length,
);
const hidden = computed(() =>
    tools.value > 0 ? [groups[0].slice(tools.value), ...groups.slice(1)] : groups.slice(visible.value),
);
const isPart = (index: number) => index === 0 && tools.value > 0;

// A sticky toolbar gives the editor its height, which the content's blocks keep clear of as the browser moves the caret
// by itself, as an arrow key does (`editor-content`).
watch(
    [bar, () => sticky],
    ([element], _, onCleanup) => {
        const addon = element?.parentElement;
        const box = addon?.parentElement;
        if (!sticky || !addon || !box) return;
        const observer = new ResizeObserver(() =>
            box.style.setProperty('--editor-toolbar-height', `${addon.offsetHeight}px`),
        );
        observer.observe(addon);
        onCleanup(() => {
            observer.disconnect();
            box.style.removeProperty('--editor-toolbar-height');
        });
    },
    { immediate: true, flush: 'post' },
);
</script>

<template>
    <SharedTips>
        <!-- Opaque, since it sticks over the text it scrolls past, on the surface the field shows. -->
        <InputGroupAddon
            align="block-start"
            data-editor-toolbar=""
            :class="
                cn(
                    'border-b',
                    sticky &&
                        'sticky top-(--sticky-offset) z-10 rounded-t-[inherit] bg-card in-data-halogen-modal:bg-popover in-data-halogen-sheet:bg-popover',
                )
            "
        >
            <Toolbar ref="toolbar" :aria-label="label" class="flex min-w-0 flex-1 flex-nowrap items-center">
                <div
                    v-for="(group, index) in groups"
                    :key="groupKey(group)"
                    :data-group="index"
                    :data-part="isPart(index) || undefined"
                    :hidden="index >= visible && !isPart(index)"
                    class="flex shrink-0 items-center gap-0.5 pe-0.5"
                >
                    <ToolbarSeparator v-if="index > 0" class="me-0.5 w-px self-stretch bg-border" />
                    <template v-for="item in isPart(index) ? group.slice(0, tools) : group" :key="itemKey(item)">
                        <ToolbarDropdown v-if="isToolGroup(item)" :group="item" />
                        <ToolbarTool v-else :tool="item" />
                    </template>
                </div>
                <div v-if="hidden.length > 0" class="flex shrink-0 items-center gap-0.5">
                    <ToolbarSeparator v-if="visible > 0" class="me-0.5 w-px self-stretch bg-border" />
                    <ToolbarMenu :name="t('forms.fields.editor.more')">
                        <template #trigger><EllipsisIcon aria-hidden="true" /></template>
                        <template #default="{ opener }">
                            <template v-for="(group, index) in hidden" :key="groupKey(group)">
                                <DropdownMenuSeparator v-if="index > 0" />
                                <template v-for="item in group" :key="itemKey(item)">
                                    <DropdownMenuGroup v-if="isToolGroup(item)">
                                        <DropdownMenuLabel>{{ item.label }}</DropdownMenuLabel>
                                        <MenuTool
                                            v-for="tool in item.tools"
                                            :key="tool"
                                            :tool="tool"
                                            textual
                                            :opener="opener"
                                        />
                                    </DropdownMenuGroup>
                                    <MenuTool v-else :tool="item" textual :opener="opener" />
                                </template>
                            </template>
                        </template>
                    </ToolbarMenu>
                </div>
            </Toolbar>
        </InputGroupAddon>
    </SharedTips>
</template>
