<script setup lang="ts">
import { isShiftEvent } from '@halogenhq/core/table';
import { Checkbox } from '@/components/ui/checkbox';
import { useTranslator } from '@/lib/i18n';
import { useSnapshot } from '@/lib/use-snapshot';
import { useRow, useRows } from './context';

const rows = useRows();
const row = useRow();
const t = useTranslator();
const checked = useSnapshot(rows.selection, ({ keys }) => keys.has(row().key));
</script>

<template>
    <Checkbox
        v-if="row().canSelect"
        class="transition-none print:hidden"
        :aria-label="t('table.selection.select_record', { title: row().title })"
        :checked="checked"
        @checked-change="
            (next: boolean | 'indeterminate', details: { event?: Event }) =>
                rows.selectRow(row().key, next === true, isShiftEvent(details.event))
        "
    />
</template>
