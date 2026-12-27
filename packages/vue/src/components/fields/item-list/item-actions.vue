<script setup lang="ts">
import type { ListAbilities } from '@halogenhq/core/list-fields';
import { CopyIcon } from '@lucide/vue';
import ItemButton from '@/components/fields/item-button.vue';
import { SortableButtons } from '@/components/fields/sortable';
import { useTranslator } from '@/lib/i18n';
import DeleteItemButton from './delete-item-button.vue';

// The slot comes before them, such as a block's Edit.
defineProps<{ itemKey: string; heading: string; can: ListAbilities; confirm: boolean }>();
const emit = defineEmits<{ clone: []; remove: [] }>();
const t = useTranslator();
</script>

<template>
    <slot />
    <SortableButtons v-if="can.buttons" :value="itemKey" :label="heading" />
    <ItemButton v-if="can.clone" :label="t('forms.fields.repeater.clone', { label: heading })" @click="emit('clone')">
        <CopyIcon />
    </ItemButton>
    <DeleteItemButton v-if="can.delete" :heading="heading" :confirm="confirm" @delete="emit('remove')" />
</template>
