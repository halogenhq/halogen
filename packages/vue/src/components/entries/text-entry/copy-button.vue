<script setup lang="ts">
import { isBlank, valueText } from '@halogenhq/core/table';
import { CopyIcon } from '@lucide/vue';
import { computed } from 'vue';
import { Button } from '@/components/patterns/button';
import { copyText } from '@/lib/clipboard';
import { useTranslator } from '@/lib/i18n';

// A button that copies the entry's value, the items of a list separated by commas, to the clipboard.
const { label, value } = defineProps<{ label: string; value: unknown }>();

const t = useTranslator();
const items = computed(() => (Array.isArray(value) ? value : [value]).filter((item) => !isBlank(item)));

const textOf = (item: unknown) => (typeof item === 'object' ? JSON.stringify(item, null, 2) : valueText(item));
</script>

<template>
    <Button
        v-if="items.length"
        variant="ghost"
        size="icon-xs"
        class="-my-0.5"
        :aria-label="t('table.copy', { label })"
        @click="copyText(items.map(textOf).join(', '), t)"
    >
        <CopyIcon />
    </Button>
</template>
