<script setup lang="ts">
import { recordKey, recordTitle, type ActionItem } from '@halogenhq/core';
import { hasShownAction, recordActionRun } from '@halogenhq/core/action-items';
import { actionsOf } from '@halogenhq/core/action-run';
import { computed } from 'vue';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import ItemTrigger from './item-trigger.vue';
import type { RowActionsProps } from './run';

const props = defineProps<RowActionsProps>();
const t = useTranslator();
const shown = computed(() => recordActionRun(props, t, toast));

// A row's one button has no frame or color, so that a page of them stays quieter than its titles. The action's color
// fills the button that confirms it.
function quiet(item: ActionItem): ActionItem {
    return 'group' in item || item.view ? item : { ...item, view: 'link', size: item.size ?? 'md', color: undefined };
}

// A slot that this row leaves empty, but another row fills, keeps its room (see `rowSlots`).
const slotOf = (name: 'primary' | 'menu') => {
    const item = props.slots[name];
    if (!item || (props.only && props.only !== name)) return [];
    if (hasShownAction(item, shown.value.states)) {
        return [{ name, item: name === 'primary' ? quiet(item) : item, shown: shown.value, isHeld: false }];
    }
    if (!props.reserved[name] || props.only) return [];
    // An invisible copy of the slot's trigger, which holds its width.
    const states = Object.fromEntries(actionsOf([item]).map((action) => [action.name, {}]));
    return [{ name, item, shown: { states, running: undefined, run: () => {} }, isHeld: true }];
};
const drawn = computed(() => [...slotOf('primary'), ...slotOf('menu')]);
const on = computed(() => ({
    view: props.view,
    inline: props.inline,
    row: recordKey(props.resource, props.record),
    title: recordTitle(props.resource, props.record),
}));
</script>

<template>
    <div class="flex items-center justify-end gap-1">
        <template v-for="slot in drawn" :key="slot.name">
            <span v-if="slot.isHeld" class="invisible" aria-hidden="true">
                <ItemTrigger :item="slot.item" :shown="slot.shown" v-bind="on" />
            </span>
            <ItemTrigger v-else :item="slot.item" :shown="slot.shown" v-bind="on" />
        </template>
    </div>
</template>
