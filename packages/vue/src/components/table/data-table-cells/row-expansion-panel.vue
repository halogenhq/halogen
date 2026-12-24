<script lang="ts">
import { lazyPart } from '@/lib/lazy';

const RowExpansion = lazyPart(() => import('@/components/table/data-table-expansion/row-expansion.vue'));
</script>

<script setup lang="ts">
import PartSuspense from '@/components/suspense.vue';
import { useRow, useRows } from './context';

// A row's expansion, with the entries it shows, loads as it first shows.
const rows = useRows();
const row = useRow();
const Drawn = () => rows.drawExpansion?.({ record: row().record }) as never;
</script>

<template>
    <template v-if="row().expanded">
        <div v-if="rows.drawExpansion" :id="rows.expansionId(row().key)" data-without-click=""><Drawn /></div>
        <PartSuspense v-else-if="rows.infolist">
            <RowExpansion
                :id="rows.expansionId(row().key)"
                :infolist="rows.infolist"
                :url="rows.listBase"
                :record-key="row().key"
                :title="row().title"
            />
        </PartSuspense>
    </template>
</template>
