<script setup lang="ts">
import type { ResourceRecord, SelectColumn } from '@halogenhq/core';
import type { CellWrite } from '@halogenhq/core/table';
import { ChevronDownIcon } from '@lucide/vue';
import { SelectTrigger } from '@ui-sdk/vue/select';
import { computed, ref, shallowRef, useTemplateRef, watchPostEffect, type ComponentPublicInstance } from 'vue';
import CellButton from './cell-button.vue';
import { CellControl, useCellWrite } from '@/components/columns/cell-write';
import CellTrigger from './cell-trigger.vue';

import { POPUP, useChoice } from './choice';
import ReadOnlyChoice from './read-only-choice.vue';
import Swatch from './swatch.vue';
import { ComboboxEmpty } from '@/components/patterns/combobox-empty';
import PopupSearch from '@/components/patterns/popup-search.vue';
import { Combobox, ComboboxContent, ComboboxItem, ComboboxList } from '@/components/ui/combobox';
import { Select, SelectContent, SelectGroup, SelectItem, SelectValue } from '@/components/ui/select';
import { useTranslator } from '@/lib/i18n';
import { elementOf } from '@/lib/element-of';
import { useListAnnouncement } from '@/lib/use-list-announcement';

const { column, value, record, write } = defineProps<{
    column: SelectColumn;
    value: unknown;
    record: ResourceRecord;
    write?: CellWrite | null;
}>();

const t = useTranslator();
const announcement = useListAnnouncement();
const { error, save, disabled } = useCellWrite(() => write);
const { chosen, placeholder, clearable, swatch } = useChoice(() => ({ column, value, record }));

const items = computed(() => [
    ...(clearable.value ? [{ value: '', label: placeholder.value }] : []),
    ...(column.options ?? []),
]);
const labels = computed(() => Object.fromEntries(items.value.map((item) => [item.value, item.label])));
// A value whose option is gone shows as it is.
const label = computed(() => labels.value[chosen.value] ?? (chosen.value || placeholder.value));
const isDisabled = (option: string) => column.disabledOptions?.includes(option) ?? false;

function choose(next: string | null) {
    const key = next ?? '';
    if (key !== chosen.value) save(key === '' ? null : key);
}

// The search is the popup's, so it starts empty at each opening, and the focus goes back to the cell.
const trigger = useTemplateRef<ComponentPublicInstance>('trigger');
const anchor = shallowRef<HTMLElement | null>(null);
watchPostEffect(() => (anchor.value = elementOf(trigger.value)));
const query = ref('');
function returnFocus(open: boolean) {
    if (!open) anchor.value?.focus();
}
</script>

<template>
    <ReadOnlyChoice v-if="disabled" :label="label" :swatch="swatch" />
    <CellControl v-else :error="error" fills>
        <Combobox
            v-if="column.searchableOptions === true"
            v-model:query="query"
            :announcement="announcement"
            :items="items.map((item) => item.value)"
            :item-to-label="(key: string) => labels[key] ?? key"
            :value="chosen"
            @value-change="choose"
            @open-change="(open: boolean) => open && (query = '')"
            @open-change-complete="returnFocus"
        >
            <CellTrigger ref="trigger" :label="column.label" :value="label" :swatch="swatch" :invalid="!!error" />
            <ComboboxContent :anchor="anchor" :class="POPUP">
                <PopupSearch
                    :label="t('table.filters.search', { label: column.label })"
                    :placeholder="t('forms.fields.select.search')"
                />
                <ComboboxEmpty>{{ t('forms.fields.select.empty') }}</ComboboxEmpty>
                <ComboboxList v-slot="{ state }">
                    <ComboboxItem
                        v-for="key in state.items as string[]"
                        :key="key"
                        :value="key"
                        :label="labels[key]"
                        :disabled="isDisabled(key)"
                    >
                        <span class="truncate">{{ labels[key] }}</span>
                    </ComboboxItem>
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
        <Select v-else :items="items" :value="chosen" @value-change="choose">
            <SelectTrigger :aria-label="column.label" :aria-invalid="!!error">
                <template #render="{ props, children }">
                    <CellButton v-bind="props"><component :is="children" /></CellButton>
                </template>
                <SelectValue class="items-center gap-1.5">
                    <Swatch :color="swatch" />
                    <span class="truncate">{{ label }}</span>
                </SelectValue>
                <ChevronDownIcon aria-hidden="true" />
            </SelectTrigger>
            <SelectContent :class="POPUP">
                <SelectGroup>
                    <SelectItem
                        v-for="item in items"
                        :key="item.value"
                        :value="item.value"
                        :disabled="isDisabled(item.value)"
                    >
                        {{ item.label }}
                    </SelectItem>
                </SelectGroup>
            </SelectContent>
        </Select>
    </CellControl>
</template>
