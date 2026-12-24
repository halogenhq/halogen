<script setup lang="ts">
import { TableIcon } from '@lucide/vue';
import { InputGroupButton } from '@/components/ui/input-group';
import { useTranslator } from '@/lib/i18n';

// Of a select that chooses from a table too.
defineProps<{ label: string }>();
const t = useTranslator();
</script>

<template>
    <InputGroupButton size="icon-xs" :aria-label="t('forms.fields.select.table_open', { label })">
        <TableIcon />
    </InputGroupButton>
</template>
