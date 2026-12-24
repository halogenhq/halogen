<script setup lang="ts">
import type { Paginator } from '@halogenhq/core';
import { pageTurn, typedPage, type PageChange } from '@halogenhq/core/table';
import { ref } from 'vue';
import { Input } from '@/components/ui/input';
import { useTranslator } from '@/lib/i18n';

const { records } = defineProps<{ records: Paginator }>();
const emit = defineEmits<{ turn: [changes: PageChange] }>();
const t = useTranslator();
const text = ref('');

function jump() {
    const page = typedPage(text.value, records.last_page);
    if (page === null) return;
    text.value = '';
    emit('turn', pageTurn(records, page));
}
</script>

<template>
    <Input
        type="number"
        inputmode="numeric"
        :min="1"
        :max="records.last_page"
        :model-value="text"
        :placeholder="t('table.pagination.jump')"
        :aria-label="t('table.pagination.jump')"
        class="w-28"
        @update:model-value="(value) => (text = String(value ?? ''))"
        @keydown.enter="jump"
    />
</template>
