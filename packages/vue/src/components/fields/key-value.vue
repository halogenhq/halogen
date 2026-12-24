<script lang="ts">
import { keyValueOf, keyValuePairs } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';

// `stored` marks a pair that the value held, whose key `withoutEditingKeys` keeps. Its own `id` keeps the row's inputs
// and their focus as the rows before it go or move.
type Row = { id: number; key: string; value: string; stored?: boolean };

let lastRow = 0;

function toRows(value: FormDataConvertible): Row[] {
    return keyValuePairs(value).map(([key, text]) => ({ id: (lastRow += 1), key, value: text, stored: true }));
}
</script>

<script setup lang="ts">
import { errorId, isBlankText, sameJson, type KeyValue } from '@halogenhq/core';
import { PlusIcon } from '@lucide/vue';
import { computed, shallowRef, useId, useTemplateRef, watch } from 'vue';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import KeyValueRow from '@/components/fields/key-value-row.vue';
import type { ControlEmits, ControlProps } from '@/components/fields/props';
import { SortableInstructions, SortableItem, SortableList } from '@/components/fields/sortable';
import { Button } from '@/components/patterns/button';
import { FieldError, FieldSet } from '@/components/ui/field';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { useItemFocus } from '@/lib/use-item-focus';
import { useOfferBack } from '@/lib/use-offer-back';

// The value holds the rows that have a key, a key once with its last row's value, as an object, or as a list in the
// rows' order where the field is `reorderable`. A row being typed keeps its place while its key is empty or repeats
// another.
const { component, value, id, ariaDescribedBy, error, disabled } = defineProps<ControlProps<KeyValue>>();
const emit = defineEmits<ControlEmits>();
const t = useTranslator();

const keyLabel = computed(() => component.keyLabel ?? t('forms.fields.key_value.key'));
const valueLabel = computed(() => component.valueLabel ?? t('forms.fields.key_value.value'));
const ordered = computed(() => !!component.reorderable);
const locked = computed(() => disabled || !!component.readOnly);
const sortable = computed(() => ordered.value && !locked.value);
const buttons = computed(() => sortable.value && !!component.reorderableWithButtons);
const instructions = useId();

const toValue = (rows: Row[]) =>
    keyValueOf(
        rows.map((row) => [row.key, row.value]),
        ordered.value,
    );

// As the user edits them, until a value that they don't write, such as a reset one, replaces them.
const rows = shallowRef(toRows(value));
watch(
    () => value,
    (next) => {
        if (!sameJson(toValue(rows.value), next ?? (ordered.value ? [] : {}))) rows.value = toRows(next);
    },
);
const ids = computed(() => rows.value.map((row) => String(row.id)));

function write(next: Row[]) {
    rows.value = next;
    emit('change', toValue(next));
}

const root = useTemplateRef('root');
const { focusAdded, focusAfter } = useItemFocus(root, ids);
const offerBack = useOfferBack<Row>((index, row) => {
    focusAdded(String(row.id));
    write([...rows.value.slice(0, index), row, ...rows.value.slice(index)]);
});

function add() {
    const row = { id: (lastRow += 1), key: '', value: '' };
    focusAdded(String(row.id));
    rows.value = [...rows.value, row];
}

function remove(index: number) {
    const row = rows.value[index];
    focusAfter(index);
    write(rows.value.filter((other) => other !== row));
    offerBack(index, row, nameOf(row, index));
}

function move(index: number, to: number) {
    const next = [...rows.value];
    next.splice(to, 0, ...next.splice(index, 1));
    write(next);
}

const nameOf = (row: Row, index: number) =>
    isBlankText(row.key) ? t('forms.fields.key_value.row', { position: index + 1 }) : row.key;

function rowProps(key: string) {
    const index = ids.value.indexOf(key);
    const row = rows.value[index];
    return {
        row: { key: row.key, value: row.value },
        index,
        name: nameOf(row, index),
        keyLabel: keyLabel.value,
        valueLabel: valueLabel.value,
        component,
        id: index === 0 ? id : undefined,
        keyLocked: !!component.readOnly || (!!component.withoutEditingKeys && !!row.stored),
        deletable: !locked.value && !component.withoutDeleting,
        buttons: buttons.value,
        isLast: index === rows.value.length - 1,
        ariaDescribedBy,
        invalid: !!error,
        disabled,
        onEdit: (part: 'key' | 'value', text: string) =>
            write(rows.value.map((other, at) => (at === index ? { ...other, [part]: text } : other))),
        onBlur: () => emit('blur'),
        onMove: (by: number) => move(index, index + by),
        onRemove: () => remove(index),
    };
}

const LINE = 'col-span-full grid grid-cols-subgrid items-center';
const HEADING = 'col-span-full grid grid-cols-subgrid text-sm text-muted-foreground';
</script>

<template>
    <FieldSet :data-invalid="!!error">
        <FieldHeading :id="id" :component="component" :legend-id="`${id}-legend`" />
        <div
            ref="root"
            tabindex="-1"
            role="group"
            :aria-labelledby="`${id}-legend`"
            class="@container grid gap-2 outline-none"
        >
            <SortableList
                v-if="rows.length > 0 && sortable"
                v-slot="{ order }"
                :keys="ids"
                :class="
                    cn(
                        'grid grid-cols-[auto_1fr_1fr_auto] gap-2',
                        buttons && '@max-md:grid-cols-[auto_minmax(0,1fr)_minmax(0,1fr)]',
                    )
                "
                @reorder="(keys) => write(keys.map((key) => rows[ids.indexOf(key)]))"
            >
                <div aria-hidden="true" :class="HEADING">
                    <span />
                    <span>{{ keyLabel }}</span>
                    <span>{{ valueLabel }}</span>
                </div>
                <SortableItem v-for="key in order" :key="key" :value="key" data-item="" :class="LINE">
                    <KeyValueRow v-bind="rowProps(key)" :handle="{ value: key, instructions }" />
                </SortableItem>
            </SortableList>
            <div v-else-if="rows.length > 0" class="grid grid-cols-[1fr_1fr_auto] gap-2">
                <div aria-hidden="true" :class="HEADING">
                    <span>{{ keyLabel }}</span>
                    <span>{{ valueLabel }}</span>
                </div>
                <div v-for="key in ids" :key="key" data-item="" :class="LINE">
                    <KeyValueRow v-bind="rowProps(key)" />
                </div>
            </div>
            <Button
                v-if="!locked && !component.withoutAdding"
                :id="rows.length === 0 ? id : undefined"
                type="button"
                variant="outline"
                size="sm"
                class="w-fit"
                data-item-add=""
                @click="add"
            >
                <PlusIcon aria-hidden="true" data-icon="inline-start" />
                {{ t('forms.fields.key_value.add') }}
            </Button>
        </div>
        <SortableInstructions v-if="sortable" :id="instructions" />
        <FieldHelperText :id="id" :component="component" :value="value" />
        <FieldError :id="errorId(id)">{{ error }}</FieldError>
    </FieldSet>
</template>
