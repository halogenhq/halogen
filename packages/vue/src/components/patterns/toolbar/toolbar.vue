<script lang="ts">
export interface ToolbarItem {
    key: string;
}
</script>

<script setup lang="ts" generic="Item extends ToolbarItem">
import { fitActions, fittingCount, takenWidth } from '@halogenhq/core/fit';
import { EllipsisIcon } from '@lucide/vue';
import { computed, onMounted, onUnmounted, ref, useTemplateRef, watch, type HTMLAttributes } from 'vue';
import { Button } from '@/components/patterns/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// A control out of the row stays in it, hidden and inert, so that it is measured again when room comes back.
const {
    items,
    label,
    size = 'default',
    isFolded = false,
    class: className,
} = defineProps<{
    items: Item[];
    label?: string;
    // The "More" button's: a small ghost one where the row's controls are, as in the selection bar, and a page's own.
    size?: 'sm' | 'default' | 'lg';
    // Keeps several items in the "More" menu, whatever the row's room. A lone one stands by itself while it fits.
    isFolded?: boolean;
    class?: HTMLAttributes['class'];
}>();
const slots = defineSlots<{
    control?: (scope: { item: Item }) => unknown;
    // The "More" menu's item that does what the control does, once the row has no room for the control.
    menuItem?: (scope: { item: Item }) => unknown;
    // Stands before the "More" button and never leaves the row, as a page's own Discussion button.
    controls?: () => unknown;
    // Ends the row after the "More" button and never leaves it, as a page's primary action.
    primary?: () => unknown;
    // The "More" menu always ends with these, apart from the rest, as a page's destructive actions.
    menuEnd?: () => unknown;
}>();
const t = useTranslator();
const row = useTemplateRef('row');
const fitting = ref(items.length);
const shown = computed(() => (isFolded && (items.length > 1 || !!slots.menuEnd) ? 0 : fitting.value));
const overflow = computed(() => items.slice(shown.value));

let observer: ResizeObserver | undefined;

function observe() {
    observer?.disconnect();
    const element = row.value!;
    const cell = element.parentElement?.matches('[data-slot="page-actions"]') ? element.parentElement : null;
    const hasControls = !!slots.controls;
    const hasPrimary = !!slots.primary;
    const alwaysMore = !!slots.menuEnd;
    const measure = () => {
        const width = (selector: string) =>
            element.querySelector<HTMLElement>(`:scope > ${selector}`)?.getBoundingClientRect().width ?? 0;
        const gap = Number.parseFloat(getComputedStyle(element).columnGap) || 0;
        const widths = [...element.querySelectorAll<HTMLElement>(':scope > [data-toolbar-item]')].map(
            (item) => item.getBoundingClientRect().width,
        );
        const more = width('[data-toolbar-more]');
        const kept =
            (hasControls ? width('[data-toolbar-controls]') + gap : 0) +
            (hasPrimary ? width('[data-toolbar-primary]') + gap : 0);
        const fixed = kept + (alwaysMore ? more + gap : 0);
        fitting.value = fittingCount(widths, element.clientWidth - fixed, gap, alwaysMore ? 0 : more);
        if (cell) fitActions(cell, element, (room) => takenWidth(widths, room - kept, gap, more, alwaysMore) + kept);
    };
    observer = new ResizeObserver(measure);
    observer.observe(element);
    for (const child of element.children) observer.observe(child);
    if (cell) observer.observe(cell.parentElement!);
    measure();
}

// Callers build the items as they render. Another set of controls is measured at once, and the observer sees a control
// that changes its width.
onMounted(() => {
    observe();
    watch(
        [
            () => items.map((item) => item.key).join('\n'),
            () => !!slots.controls,
            () => !!slots.primary,
            () => !!slots.menuEnd,
        ],
        observe,
        {
            flush: 'post',
        },
    );
});
onUnmounted(() => observer?.disconnect());

// An action run from the menu returns the focus to the "More" button.
defineExpose({ more: () => row.value?.querySelector<HTMLButtonElement>(':scope > [data-toolbar-more] > button') });
</script>

<template>
    <div ref="row" role="group" :aria-label="label" :class="cn('relative flex min-w-0 items-center gap-2', className)">
        <div
            v-for="(item, index) in items"
            :key="item.key"
            data-toolbar-item=""
            :data-overflow="index >= shown ? '' : undefined"
            :inert="index >= shown"
            class="flex shrink-0 data-overflow:pointer-events-none data-overflow:invisible data-overflow:absolute"
        >
            <slot name="control" :item="item" />
        </div>
        <div v-if="$slots.controls" data-toolbar-controls="" class="flex flex-none items-center gap-2">
            <slot name="controls" />
        </div>
        <div
            data-toolbar-more=""
            :data-overflow="overflow.length > 0 || $slots.menuEnd ? undefined : ''"
            :inert="overflow.length === 0 && !$slots.menuEnd"
            class="data-overflow:pointer-events-none data-overflow:invisible data-overflow:absolute"
        >
            <DropdownMenu>
                <DropdownMenuTrigger :aria-label="t('actions.more')">
                    <template #render="{ props, children }">
                        <Button
                            :variant="size === 'sm' ? 'ghost' : 'outline'"
                            :size="size === 'default' ? 'icon' : `icon-${size}`"
                            v-bind="props"
                        >
                            <component :is="children" />
                        </Button>
                    </template>
                    <EllipsisIcon aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align="end" class="w-max!">
                    <DropdownMenuGroup v-if="overflow.length > 0">
                        <template v-for="item in overflow" :key="item.key"
                            ><slot name="menuItem" :item="item"
                        /></template>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator v-if="$slots.menuEnd && overflow.length > 0" />
                    <slot name="menuEnd" />
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
        <div v-if="$slots.primary" data-toolbar-primary="" class="flex max-w-(--primary-width) flex-none *:max-w-full">
            <slot name="primary" />
        </div>
    </div>
</template>
