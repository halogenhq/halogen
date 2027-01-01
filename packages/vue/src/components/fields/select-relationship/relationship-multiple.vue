<script setup lang="ts">
import type { SelectOption } from '@halogenhq/core';
import { optionOf } from '@halogenhq/core/choices';
import { computed, shallowRef, useTemplateRef } from 'vue';
import { Chips, Options, type ListEmits, type ListProps } from '@/components/fields/select-parts';
import { Combobox, useComboboxAnchor } from '@/components/ui/combobox';
import { useListAnnouncement } from '@/lib/use-list-announcement';
import CreateOption from './create-option.vue';
import RelatedModals from './related-modals.vue';
import TableButton from './table-button.vue';
import { useRelatedSearch, type Related } from './use-related-search';

// The chips of the records that a many-to-many select links, over a combobox that searches them on the server.
const { choice, value, labels, related } = defineProps<ListProps & { labels: SelectOption[]; related: Related }>();
const emit = defineEmits<ListEmits>();
const announcement = useListAnnouncement();
const anchor = useComboboxAnchor();
const modals = useTemplateRef('modals');

// The chosen records keep their labels while the options show the results of another search.
const known = shallowRef(labels);
const {
    options,
    failed,
    total,
    props: searching,
} = useRelatedSearch(
    () => related,
    () => [],
);
const all = computed(() => [...known.value, ...options.value]);
const label = (key: string) => optionOf(all.value, key).label;
const isDisabled = (key: string) => choice.disabledOptions.includes(key);
const creates = computed(
    () => related.optionForm.create && (choice.maxItems === null || value.length < choice.maxItems),
);

function onValueChange(keys: string[]) {
    const added = options.value.filter(
        (option) => keys.includes(option.value) && !known.value.some((other) => other.value === option.value),
    );
    if (added.length > 0) known.value = [...known.value, ...added];
    emit('change', keys);
}

function onSaved(option: SelectOption) {
    known.value = [...known.value.filter((other) => other.value !== option.value), option];
    if (!value.includes(option.value)) emit('change', [...value, option.value]);
}

function chooseFromTable(chosen: SelectOption[]) {
    known.value = chosen;
    emit(
        'change',
        chosen.map((option) => option.value),
    );
}
</script>

<template>
    <Combobox
        v-bind="searching"
        multiple
        :announcement="announcement"
        :auto-highlight="creates"
        :item-to-label="label"
        :max-selected="choice.maxItems ?? undefined"
        :name="choice.name"
        :required="choice.required"
        :disabled="choice.disabled"
        :read-only="choice.readOnly"
        :value="value"
        @value-change="onValueChange"
    >
        <Chips
            ref="anchor"
            :choice="choice"
            :label="label"
            @reorder="(keys) => emit('change', keys)"
            @blur="emit('blur')"
        >
            <template #actions>
                <TableButton v-if="related.table.show" :label="related.table.label" @click="modals?.choose()" />
            </template>
        </Chips>
        <Options
            :choice="choice"
            :options="options"
            :is-disabled="isDisabled"
            :anchor="anchor"
            :failed="failed"
            :total="total"
        >
            <CreateOption v-if="creates" @create="(query) => modals?.create(query)" />
        </Options>
    </Combobox>
    <RelatedModals
        ref="modals"
        :related="related"
        :chosen="value.map((key) => optionOf(all, key))"
        multiple
        :max-items="choice.maxItems"
        :disabled-options="choice.disabledOptions"
        @saved="onSaved"
        @choose="chooseFromTable"
    />
</template>
