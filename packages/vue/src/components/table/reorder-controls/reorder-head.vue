<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { TableHead } from '@/components/ui/table';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

const { class: className } = defineProps<{ rowSpan?: number; class?: HTMLAttributes['class'] }>();
const t = useTranslator();
</script>

<template>
    <TableHead :rowspan="rowSpan" :class="cn('w-9', className)">
        <span class="sr-only">{{ t('forms.fields.sortable.column') }}</span>
    </TableHead>
</template>
