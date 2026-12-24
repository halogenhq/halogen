<script setup lang="ts">
import { ToolbarButton } from '@ui-sdk/vue/toolbar';
import { shallowRef, type HTMLAttributes } from 'vue';
import { toolClass } from '@/components/fields/tool-button.vue';
import { NameTip } from '@/components/patterns/tip';
import { DropdownMenu, DropdownMenuContent, DropdownMenuTrigger } from '@/components/ui/dropdown-menu';
import { cn } from '@/lib/cn';
import { elementOf } from '@/lib/element-of';

defineOptions({ inheritAttrs: false });

// A tool of the toolbar that opens a menu: the `trigger` slot is its icon, and the default one the menu, given the
// trigger, where the link's popover opens since the menu closes as it does.
const { class: className, contentClass = 'min-w-48' } = defineProps<{
    name: string;
    class?: HTMLAttributes['class'];
    contentClass?: string;
}>();
const trigger = shallowRef<HTMLElement | null>(null);
const opener = () => trigger.value;
</script>

<template>
    <DropdownMenu>
        <NameTip :name="name">
            <template #render="{ props, children }">
                <ToolbarButton v-bind="{ ...$attrs, ...props }" :class="cn(toolClass, className)" @mousedown.prevent>
                    <template #render="button">
                        <DropdownMenuTrigger
                            v-bind="button.props"
                            :ref="(drawn) => (trigger = elementOf(drawn as never))"
                        >
                            <component :is="button.children" />
                        </DropdownMenuTrigger>
                    </template>
                    <component :is="children" />
                </ToolbarButton>
            </template>
            <slot name="trigger" />
        </NameTip>
        <DropdownMenuContent :class="cn('w-auto', contentClass)"><slot :opener="opener" /></DropdownMenuContent>
    </DropdownMenu>
</template>
