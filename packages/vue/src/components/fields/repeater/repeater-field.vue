<script setup lang="ts">
import { errorId, initialValues, shownFields, type FormValues } from '@halogenhq/core';
import { choiceLayout, gridColumns } from '@halogenhq/core/grid';
import { foldsTogether, listAbilities, itemsOf, type Fold } from '@halogenhq/core/list-fields';
import { computed, shallowRef, useId, useTemplateRef } from 'vue';
import { FieldHeading, FieldHelperText, LEGEND_ROW } from '@/components/fields/field-label';
import {
    AddButton,
    FoldButtons,
    ItemList,
    useItemKeys,
    useListEdits,
    type ListFieldProps,
} from '@/components/fields/item-list';
import { SortableInstructions } from '@/components/fields/sortable';
import { SharedTips } from '@/components/patterns/tip';
import { FieldError, FieldSet } from '@/components/ui/field';
import { TableBody } from '@/components/ui/table';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { useFormSelector } from '@/lib/use-form-store';
import CardItem from './card-item.vue';
import RepeaterTable from './repeater-table.vue';
import type { RowProps } from './row';
import TableItem from './table-item.vue';

// An item's fields evaluate their conditions over the item, and show the server's errors under their path, such as
// `members.1.name`. A collapsed item keeps its fields mounted, and expands when one of them has an error or fails the
// browser's validation.
const { component, context, id, error, disabled } = defineProps<ListFieldProps<'Repeater'>>();
const { store } = context;
const t = useTranslator();
const instructions = useId();
const root = useTemplateRef('root');
const fold = shallowRef<Fold>();

const count = useFormSelector(store, (form) => itemsOf(form, component.name).length);
const { keys, initial } = useItemKeys(store, () => component.name);
const can = computed(() =>
    listAbilities(component, disabled, component.maxItems != null && count.value >= component.maxItems),
);
const edit = useListEdits<FormValues>(store, () => component, keys, root);
const add = (index: number) => edit.insert(index, initialValues(shownFields(component.children, context.operation)));
const clone = (index: number) =>
    edit.insert(index + 1, structuredClone(store.item(component.name, index).getSnapshot().values));

const row = (index: number, itemKey: string, sortable: boolean): RowProps => ({
    component,
    context,
    id: `${id}.${index}`,
    index,
    can: can.value,
    edit,
    clone,
    itemKey,
    instructions: sortable ? instructions : undefined,
});

const grid = computed(() => (component.grid && !component.simple ? gridColumns(component.grid) : undefined));
const layout = computed(() =>
    grid.value
        ? choiceLayout(grid.value)
        : { className: cn('grid grid-cols-1', component.compact ? 'gap-2' : 'gap-3'), style: undefined },
);

// An empty list is one line, its label and its Add button.
const EMPTY = cn(LEGEND_ROW, 'justify-between [&>[role=alert]]:basis-full [&>p]:basis-full');
</script>

<template>
    <!-- A fieldset is at least as wide as its content, and an item's header doesn't wrap: on a phone the items would
    widen the field past its column rather than cut their headings short. -->
    <FieldSet
        :data-invalid="!!error"
        :data-empty="count === 0 || undefined"
        :class="cn('min-w-0', count === 0 && EMPTY)"
    >
        <FieldHeading :id="id" :component="component" :legend-id="`${id}-legend`" />
        <div
            ref="root"
            tabindex="-1"
            role="group"
            :aria-labelledby="`${id}-legend`"
            class="grid grid-cols-1 gap-3 outline-none"
        >
            <FoldButtons v-if="foldsTogether(component, count)" @fold="(next) => (fold = next)" />
            <SharedTips v-if="count > 0">
                <RepeaterTable v-if="component.table?.length" :component="component" :can="can">
                    <ItemList :keys="keys" :reorderable="can.reorder" @reorder="edit.reorder">
                        <template #render="{ props, children }">
                            <TableBody v-bind="props" class="@max-xl/rows:block">
                                <component :is="children" />
                            </TableBody>
                        </template>
                        <template #default="{ index, itemKey, sortable }">
                            <TableItem v-bind="row(index, itemKey, sortable)" />
                        </template>
                    </ItemList>
                </RepeaterTable>
                <ItemList
                    v-else
                    v-slot="{ index, itemKey, sortable }"
                    :keys="keys"
                    :reorderable="can.reorder"
                    :orientation="grid ? 'grid' : 'vertical'"
                    :class="layout.className"
                    :style="layout.style"
                    @reorder="edit.reorder"
                >
                    <CardItem
                        v-bind="row(index, itemKey, sortable)"
                        :collapsed="!!component.collapsed && initial.has(itemKey)"
                        :fold="fold"
                        :adds-between="can.add && !!component.addBetween && !grid && index < count - 1"
                        @add="add(index + 1)"
                    />
                </ItemList>
            </SharedTips>
            <AddButton v-if="can.add" :id="count === 0 ? id : undefined" @click="add(count)">
                {{ component.addActionLabel ?? t('forms.fields.repeater.add', { label: component.label }) }}
            </AddButton>
        </div>
        <SortableInstructions v-if="can.reorder" :id="instructions" />
        <FieldHelperText :id="id" :component="component" />
        <FieldError :id="errorId(id)">{{ error }}</FieldError>
    </FieldSet>
</template>
