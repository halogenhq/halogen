<script setup lang="ts">
import type { ListAbilities } from '@halogenhq/core/list-fields';
import { CopyIcon } from '@lucide/vue';
import ItemButton from '@/components/fields/item-button.vue';
import { MovesMenu, SortableMoves } from '@/components/fields/moves-menu';
import { SortableButtons } from '@/components/fields/sortable';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import DeleteItemButton from './delete-item-button.vue';

// The slot comes before them, such as a block's Edit.
defineProps<{ itemKey: string; heading: string; can: ListAbilities; confirm: boolean; inTable?: boolean }>();
const emit = defineEmits<{ clone: []; remove: [] }>();
const t = useTranslator();

// A table's row folds the moves into a menu, unless the rows stack or the table is wide.
const FOLDS = { buttons: '@xl/rows:@max-5xl/rows:hidden', menu: '@max-xl/rows:hidden @5xl/rows:hidden' };
</script>

<template>
    <slot />
    <div v-if="can.buttons" :class="cn('contents', inTable && FOLDS.buttons)">
        <SortableButtons :value="itemKey" :label="heading" />
    </div>
    <ItemButton v-if="can.clone" :label="t('forms.fields.repeater.clone', { label: heading })" @click="emit('clone')">
        <CopyIcon />
    </ItemButton>
    <DeleteItemButton v-if="can.delete" :heading="heading" :confirm="confirm" @delete="emit('remove')" />
    <div v-if="can.buttons && inTable" :class="FOLDS.menu">
        <MovesMenu :title="heading"><SortableMoves :value="itemKey" /></MovesMenu>
    </div>
</template>
