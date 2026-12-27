<script setup lang="ts">
import { ArrowDownUpIcon, CheckIcon } from '@lucide/vue';
import { DisabledTrigger } from '@/components/actions/action-trigger';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';
import { reorderChunk, treeReorderChunk } from './chunk';

// The server writes every record's position, so the rows move only while the list shows them all in the table's order.
// The rows' code starts loading as the pointer or the focus reaches the button.
const { nested } = defineProps<{
    reordering: boolean;
    inTableOrder: boolean;
    // Whether the rows stand in a tree.
    nested?: boolean;
}>();
defineEmits<{ toggle: [reordering: boolean] }>();
const t = useTranslator();
const load = () => void (nested ? treeReorderChunk() : reorderChunk());
</script>

<template>
    <DisabledTrigger
        v-if="!reordering && !inTableOrder"
        :button="{ size: 'md' }"
        :reason="t('table.reorder.unavailable')"
    >
        <ArrowDownUpIcon aria-hidden="true" />
        {{ t('table.reorder.enable') }}
    </DisabledTrigger>
    <Button
        v-else
        :variant="reordering ? 'default' : 'outline'"
        @pointerenter="load"
        @focus="load"
        @click="$emit('toggle', !reordering)"
    >
        <CheckIcon v-if="reordering" aria-hidden="true" />
        <ArrowDownUpIcon v-else aria-hidden="true" />
        {{ t(reordering ? 'table.reorder.disable' : 'table.reorder.enable') }}
    </Button>
</template>
