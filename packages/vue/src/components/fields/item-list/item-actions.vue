<script setup lang="ts">
import type { ListAbilities } from '@halogenhq/core/list-fields';
import { ArrowDownIcon, ArrowUpIcon, CopyIcon } from '@lucide/vue';
import ItemButton from '@/components/fields/item-button.vue';
import { useTranslator } from '@/lib/i18n';
import DeleteItemButton from './delete-item-button.vue';

// The slot comes before them, such as a block's Edit.
defineProps<{ index: number; count: number; heading: string; can: ListAbilities; confirm: boolean }>();
const emit = defineEmits<{ move: [to: number]; clone: []; remove: [] }>();
const t = useTranslator();
</script>

<template>
    <slot />
    <template v-if="can.buttons">
        <ItemButton
            :label="t('forms.fields.repeater.move_up', { label: heading })"
            :disabled="index === 0"
            @click="emit('move', index - 1)"
        >
            <ArrowUpIcon />
        </ItemButton>
        <ItemButton
            :label="t('forms.fields.repeater.move_down', { label: heading })"
            :disabled="index === count - 1"
            @click="emit('move', index + 1)"
        >
            <ArrowDownIcon />
        </ItemButton>
    </template>
    <ItemButton v-if="can.clone" :label="t('forms.fields.repeater.clone', { label: heading })" @click="emit('clone')">
        <CopyIcon />
    </ItemButton>
    <DeleteItemButton v-if="can.delete" :heading="heading" :confirm="confirm" @delete="emit('remove')" />
</template>
