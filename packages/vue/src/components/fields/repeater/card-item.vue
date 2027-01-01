<script setup lang="ts">
import { errorId } from '@halogenhq/core';
import { gridColumns } from '@halogenhq/core/grid';
import type { Fold } from '@halogenhq/core/list-fields';
import { AddBetween, ListItem } from '@/components/fields/item-list';
import { SortableHandle } from '@/components/fields/sortable';
import GridItems from '@/components/form/form-items/grid-items.vue';
import { FieldError } from '@/components/ui/field';
import { useTranslator } from '@/lib/i18n';
import RepeaterItem from './repeater-item.vue';
import { useRow, type RowProps } from './row';
import RowActions from './row-actions.vue';

const props = defineProps<RowProps & { collapsed: boolean; fold?: Fold; addsBetween: boolean }>();
const emit = defineEmits<{ add: [] }>();
const t = useTranslator();
const { item, error, invalid, heading, context: inner } = useRow(props);
</script>

<template>
    <ListItem :value="itemKey" :sortable="instructions !== undefined">
        <div v-if="component.simple" role="group" :aria-label="heading" class="grid gap-1">
            <div class="flex items-start gap-1">
                <SortableHandle v-if="instructions" :value="itemKey" :label="heading" :instructions="instructions" />
                <div class="min-w-0 flex-1">
                    <GridItems
                        :components="component.children"
                        :columns="gridColumns(component.columns)"
                        :context="inner"
                    />
                </div>
                <RowActions :row="props" :item="item" :heading="heading" />
            </div>
            <FieldError v-if="error" :id="errorId(id)">{{ error }}</FieldError>
        </div>
        <RepeaterItem
            v-else
            :heading="heading"
            :collapsible="!!component.collapsible"
            :collapsed="collapsed"
            :fold="fold"
            :compact="!!component.compact"
            :invalid="invalid"
            :error="error"
            :error-id="errorId(id)"
        >
            <template v-if="instructions" #handle>
                <SortableHandle :value="itemKey" :label="heading" :instructions="instructions" />
            </template>
            <template #actions><RowActions :row="props" :item="item" :heading="heading" /></template>
            <GridItems :components="component.children" :columns="gridColumns(component.columns)" :context="inner" />
        </RepeaterItem>
        <AddBetween
            v-if="addsBetween"
            :label="t('forms.fields.repeater.add_between', { label: heading })"
            @click="emit('add')"
        />
    </ListItem>
</template>
