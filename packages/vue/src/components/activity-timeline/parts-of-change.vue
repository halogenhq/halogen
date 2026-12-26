<script setup lang="ts">
import type { ChangeParts } from '@halogenhq/core/activity';
import { useTranslator } from '@/lib/i18n';
import ItemList from './item-list.vue';

defineProps<{ parts: ChangeParts }>();
const t = useTranslator();
</script>

<template>
    <div v-if="parts.kind === 'items'" class="grid gap-2">
        <ItemList :items="parts.items" />
        <p v-if="parts.reordered">{{ t('activity.items.reordered') }}</p>
    </div>
    <ul v-else class="grid gap-0.5 wrap-anywhere">
        <li v-if="parts.added.length > 0">{{ t('activity.items.added', { name: parts.added.join(', ') }) }}</li>
        <li v-if="parts.removed.length > 0" class="text-muted-foreground">
            {{ t('activity.items.removed', { name: parts.removed.join(', ') }) }}
        </li>
    </ul>
</template>
