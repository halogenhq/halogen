<script setup lang="ts">
import type { Action, ActionItem, RecordActionState } from '@halogenhq/core';
import { dangerOnly, groupKey, headerSlots, type PrimaryChoice } from '@halogenhq/core/action-items';
import { computed, useTemplateRef, type HTMLAttributes } from 'vue';
import { ActionGroupMenu, MenuItems } from '@/components/actions/action-group-menu';
import { ActionMenuItem, ActionTrigger } from '@/components/actions/action-trigger';
import { useFoldsActions, useIsPageHeader } from '@/components/patterns/page-header';
import { Toolbar } from '@/components/patterns/toolbar';
import { DropdownMenuGroup, DropdownMenuLabel, DropdownMenuSeparator } from '@/components/ui/dropdown-menu';
import { useTranslator } from '@/lib/i18n';
import type { States } from './slots';

const {
    items: given,
    states: givenStates,
    running,
    choice,
    label,
    class: className,
} = defineProps<{
    items: ActionItem[];
    // The bar doesn't show an action without a state.
    states: Record<string, RecordActionState>;
    running?: string;
    choice: PrimaryChoice;
    // A bar that isn't the page's, as a relation manager's, names itself apart from the page header's.
    label?: string;
    class?: HTMLAttributes['class'];
}>();
const emit = defineEmits<{
    // A modal that the action opens returns the focus to `trigger`.
    run: [action: Action, trigger: HTMLElement | null];
}>();
defineSlots<{
    // The page's own primary control, such as a list's New button, in place of an action's.
    primary?: () => unknown;
    // The page's own controls, such as its Discussion button, which sit before the primary one and never leave the row.
    controls?: () => unknown;
}>();

const t = useTranslator();
const isFolded = useFoldsActions();
const isPage = useIsPageHeader();
const size = isPage ? 'lg' : 'md';
const toolbar = useTemplateRef<{ more: () => HTMLButtonElement | null | undefined }>('toolbar');

const states = computed((): States =>
    isPage
        ? Object.fromEntries(Object.entries(givenStates).map(([name, state]) => [name, { ...state, color: undefined }]))
        : givenStates,
);
// A page's header has one filled action, in the panel's primary, and a colour there would read as a state. The declared
// colours pick the main action before the header leaves them out.
const slotted = computed(() => {
    const { primary, rest, folded, destructive } = headerSlots(given, (action) => !!givenStates[action.name], choice);
    const drawn = <Item extends ActionItem>(item: Item) => (isPage ? (dangerOnly(item, givenStates) as Item) : item);
    return {
        primary: primary && drawn(primary),
        rest: rest.map(drawn),
        folded: folded.map(drawn),
        destructive: destructive.map(drawn),
    };
});
const items = computed(() =>
    slotted.value.rest.map((item) => ({ key: 'group' in item ? groupKey(item) : item.name, item })),
);
const hasMenuEnd = computed(() => slotted.value.folded.length > 0 || slotted.value.destructive.length > 0);

const triggerOf = (action: Action, style: Partial<Action>) => ({
    action: { ...action, size: action.size ?? size, ...style },
    state: states.value[action.name],
    view: 'button' as const,
    running: running === action.name,
    onRun: (element: HTMLElement) => emit('run', action, element),
});
const fromMenu = (action: Action) => emit('run', action, toolbar.value?.more() ?? null);
const itemOf = (action: Action) => ({
    action,
    state: states.value[action.name],
    running: running === action.name,
    onRun: () => fromMenu(action),
});
const filled = computed(
    () =>
        slotted.value.primary &&
        triggerOf(slotted.value.primary, { color: slotted.value.primary.color ?? 'primary', outlined: false }),
);
</script>

<template>
    <Toolbar
        v-if="items.length > 0 || $slots.primary || filled || $slots.controls || hasMenuEnd"
        ref="toolbar"
        :items="items"
        :label="label ?? t('layout.page_actions')"
        :size="isPage ? 'lg' : 'default'"
        :is-folded="isFolded"
        :class="className"
    >
        <template #control="{ item: { item } }">
            <ActionGroupMenu
                v-if="'group' in item"
                :group="{ ...item, size: item.size ?? size }"
                :states="states"
                :running="running"
                @run="(action, trigger) => emit('run', action, trigger)"
            />
            <ActionTrigger
                v-else
                v-bind="triggerOf(item, { outlined: !(isPage && item.color === 'danger') || item.outlined })"
            />
        </template>
        <template #menuItem="{ item: { item } }">
            <DropdownMenuGroup v-if="'group' in item">
                <DropdownMenuLabel v-if="item.label">{{ item.label }}</DropdownMenuLabel>
                <MenuItems :items="item.group" :states="states" :running="running" @run="fromMenu" />
            </DropdownMenuGroup>
            <ActionMenuItem v-else v-bind="itemOf(item)" />
        </template>
        <template v-if="$slots.controls || $slots.primary || filled" #primary>
            <!-- The toolbar's own gap, so that the page's controls sit as its actions do. -->
            <div v-if="$slots.controls" class="flex items-center gap-2">
                <slot name="controls" />
                <slot name="primary"><ActionTrigger v-if="filled" v-bind="filled" /></slot>
            </div>
            <slot v-else name="primary"><ActionTrigger v-if="filled" v-bind="filled" /></slot>
        </template>
        <template v-if="hasMenuEnd" #menuEnd>
            <template v-for="(group, index) in slotted.folded" :key="groupKey(group)">
                <DropdownMenuSeparator v-if="index > 0" />
                <DropdownMenuGroup>
                    <MenuItems :items="group.group" :states="states" :running="running" @run="fromMenu" />
                </DropdownMenuGroup>
            </template>
            <DropdownMenuSeparator v-if="slotted.folded.length > 0 && slotted.destructive.length > 0" />
            <ActionMenuItem v-for="action in slotted.destructive" :key="action.name" v-bind="itemOf(action)" />
        </template>
    </Toolbar>
</template>
