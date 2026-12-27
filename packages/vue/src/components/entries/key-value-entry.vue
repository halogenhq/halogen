<script setup lang="ts">
import { isBlankText, keyValuePairs, type KeyValueEntry } from '@halogenhq/core';
import { computed } from 'vue';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { useTranslator } from '@/lib/i18n';

const { component, value } = defineProps<{ component: KeyValueEntry; value: unknown }>();

const t = useTranslator();
const rows = computed(() => keyValuePairs(value));
</script>

<template>
    <p v-if="!rows.length" class="text-sm text-muted-foreground">{{ component.placeholder ?? '—' }}</p>
    <div v-else class="overflow-hidden rounded-md border">
        <Table>
            <TableHeader>
                <TableRow>
                    <TableHead>{{ component.keyLabel ?? t('forms.fields.key_value.key') }}</TableHead>
                    <TableHead>{{ component.valueLabel ?? t('forms.fields.key_value.value') }}</TableHead>
                </TableRow>
            </TableHeader>
            <TableBody>
                <TableRow v-for="([key, text], index) in rows" :key="`${index}:${key}`">
                    <TableCell class="font-medium wrap-anywhere whitespace-normal"><bdi>{{ key }}</bdi></TableCell>
                    <TableCell class="wrap-anywhere whitespace-normal text-muted-foreground"
                        ><bdi>{{ isBlankText(text) ? '—' : text }}</bdi></TableCell
                    >
                </TableRow>
            </TableBody>
        </Table>
    </div>
</template>
