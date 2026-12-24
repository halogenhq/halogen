<script setup lang="ts">
import { cellState, type ResourceRecord, type SelectColumn } from '@halogenhq/core';
import type { CellWrite } from '@halogenhq/core/table';
import { computed, ref, shallowRef, useTemplateRef, watch, watchPostEffect, type ComponentPublicInstance } from 'vue';
import { CellControl, useCellWrite } from '@/components/columns/cell-write';
import CellTrigger from './cell-trigger.vue';

import { POPUP, useChoice } from './choice';
import ReadOnlyChoice from './read-only-choice.vue';
import { useRelatedSearch } from '@/components/fields/select-relationship';
import { ComboboxEmpty, ComboboxNote } from '@/components/patterns/combobox-empty';
import PopupSearch from '@/components/patterns/popup-search.vue';
import { Combobox, ComboboxContent, ComboboxItem, ComboboxList } from '@/components/ui/combobox';
import { useTranslator } from '@/lib/i18n';
import { elementOf } from '@/lib/element-of';
import { useListAnnouncement } from '@/lib/use-list-announcement';

// Loads the options as it opens, and searches them on the server. The chosen record shows by the label that its row
// carries.
const { column, value, record, write, optionsUrl } = defineProps<{
    column: SelectColumn;
    value: unknown;
    record: ResourceRecord;
    write?: CellWrite | null;
    optionsUrl?: string;
}>();

const t = useTranslator();
const announcement = useListAnnouncement();
const { error, save, disabled } = useCellWrite(() => write);
const { chosen, placeholder, clearable, swatch } = useChoice(() => ({ column, value, record }));

const label = computed(() => cellState(record, column.name)?.label);
// Every record the cell has shown keeps its label, so a failed write's rollback, which restores the key alone, and a
// search whose results leave the chosen record out still name it. A reload's label is the server's for the key that the
// row then holds.
const known = shallowRef<Record<string, string>>({});
watch(
    label,
    (label) => {
        if (chosen.value !== '' && label !== undefined) known.value = { ...known.value, [chosen.value]: label };
    },
    { immediate: true },
);

const related = useRelatedSearch(
    () => ({ url: optionsUrl ?? '', preload: false, params: {} }),
    () =>
        chosen.value === ''
            ? []
            : [{ value: chosen.value, label: known.value[chosen.value] ?? label.value ?? chosen.value }],
);
const options = computed(() => related.options.value);

const query = ref('');
const keys = computed(() => [
    ...(query.value === '' && clearable.value ? [''] : []),
    ...options.value.map((option) => option.value),
]);

function labelFor(key: string) {
    if (key === '') return placeholder.value;
    const option = options.value.find((candidate) => candidate.value === key)?.label;
    return key === chosen.value
        ? (known.value[key] ?? label.value ?? option ?? key)
        : (option ?? known.value[key] ?? key);
}

function choose(next: string | null) {
    const key = next ?? '';
    const option = options.value.find((candidate) => candidate.value === key);
    if (option) known.value = { ...known.value, [option.value]: option.label };
    if (key !== chosen.value) save(key === '' ? null : key);
}

// The search is the popup's, so it starts empty at each opening, and the server searches what it holds.
const trigger = useTemplateRef<ComponentPublicInstance>('trigger');
const anchor = shallowRef<HTMLElement | null>(null);
watchPostEffect(() => (anchor.value = elementOf(trigger.value)));
function search(text: string, details: { reason: string; composing?: boolean }) {
    query.value = text;
    related.props.value.onQueryChange(text, details);
}
function changeOpen(open: boolean) {
    related.props.value.onOpenChange(open);
    if (open && query.value !== '') search('', { reason: 'input-change' });
}
function returnFocus(open: boolean) {
    if (!open) anchor.value?.focus();
}

const loading = computed(() => related.props.value.status === 'loading');
const message = computed(() => {
    if (loading.value) return t('forms.fields.select.searching');
    return related.failed.value ? t('forms.fields.select.failed') : t('forms.fields.select.empty');
});
</script>

<template>
    <ReadOnlyChoice v-if="disabled" :label="labelFor(chosen)" :swatch="swatch" />
    <CellControl v-else :error="error" fills>
        <Combobox
            v-bind="related.props.value"
            :announcement="announcement"
            :items="keys"
            :item-to-label="labelFor"
            :value="chosen"
            :query="query"
            :disabled="optionsUrl === undefined"
            @value-change="choose"
            @query-change="search"
            @open-change="changeOpen"
            @open-change-complete="returnFocus"
        >
            <CellTrigger
                ref="trigger"
                :label="column.label"
                :value="labelFor(chosen)"
                :swatch="swatch"
                :invalid="!!error"
            />
            <ComboboxContent :anchor="anchor" :class="POPUP">
                <PopupSearch
                    v-if="column.searchableOptions === true"
                    :label="t('table.filters.search', { label: column.label })"
                    :placeholder="t('forms.fields.select.search')"
                />
                <ComboboxEmpty>{{ message }}</ComboboxEmpty>
                <ComboboxList v-slot="{ state }">
                    <ComboboxItem v-for="key in state.items as string[]" :key="key" :value="key" :label="labelFor(key)">
                        <span class="truncate">{{ labelFor(key) }}</span>
                    </ComboboxItem>
                </ComboboxList>
                <ComboboxNote v-if="keys.length > 0 && (related.failed.value || (loading && options.length === 0))">{{
                    message
                }}</ComboboxNote>
            </ComboboxContent>
        </Combobox>
    </CellControl>
</template>
