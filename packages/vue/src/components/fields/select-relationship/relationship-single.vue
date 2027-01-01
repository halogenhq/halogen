<script setup lang="ts">
import type { SelectOption } from '@halogenhq/core';
import { optionOf } from '@halogenhq/core/choices';
import { PencilIcon } from '@lucide/vue';
import { computed, shallowRef, useTemplateRef, type ComponentPublicInstance } from 'vue';
import {
    Options,
    SearchInput,
    useSelectedLabel,
    type SingleEmits,
    type SingleProps,
} from '@/components/fields/select-parts';
import { Combobox } from '@/components/ui/combobox';
import { InputGroupButton } from '@/components/ui/input-group';
import { useTranslator } from '@/lib/i18n';
import { useListAnnouncement } from '@/lib/use-list-announcement';
import CreateOption from './create-option.vue';
import RelatedModals from './related-modals.vue';
import TableButton from './table-button.vue';
import { useRelatedSearch, type Related } from './use-related-search';

// A combobox over a related model's records, searched on the server as the user types. It starts with the chosen
// record, labelled by the preloaded label, and loads the first records when it opens.
const { choice, value, label, related } = defineProps<SingleProps & { label?: string; related: Related }>();
const emit = defineEmits<SingleEmits>();
const t = useTranslator();
const announcement = useListAnnouncement();
const input = useTemplateRef('input');
const modals = useTemplateRef('modals');
const selected = useSelectedLabel(() => input.value?.input());

// The chosen record keeps its label while the options show the results of another search.
const known = shallowRef<SelectOption[]>(value === null ? [] : [{ value, label: label ?? value }]);
const {
    options,
    failed,
    total,
    props: searching,
} = useRelatedSearch(
    () => related,
    () => known.value,
);
const all = computed(() => [...known.value, ...options.value]);
const isDisabled = (key: string) => choice.disabledOptions.includes(key);

function choose(key: string | null, option = options.value.find((option) => option.value === key)) {
    if (option) known.value = [option];
    emit('change', key);
}

function chooseFromTable(chosen: SelectOption[]) {
    known.value = chosen;
    emit('change', chosen[0]?.value ?? null);
}
</script>

<template>
    <Combobox
        v-bind="searching"
        :announcement="announcement"
        :auto-highlight="related.optionForm.create"
        :item-to-label="(key: string) => optionOf(all, key).label"
        :name="choice.name"
        :required="choice.required"
        :disabled="choice.disabled"
        :read-only="choice.readOnly"
        :value="value"
        @open-change="selected.onOpenChange"
        @open-change-complete="selected.onOpenChangeComplete"
        @value-change="(key: string | null) => choose(key)"
    >
        <SearchInput ref="input" :choice="choice" @blur="emit('blur')">
            <template #actions>
                <InputGroupButton
                    v-if="value !== null && related.optionForm.edit"
                    size="icon-xs"
                    :aria-label="t('forms.fields.select.edit_option', { label: related.optionForm.label })"
                    @click="modals?.edit(value)"
                >
                    <PencilIcon />
                </InputGroupButton>
                <TableButton v-if="related.table.show" :label="related.table.label" @click="modals?.choose()" />
            </template>
        </SearchInput>
        <Options
            :choice="choice"
            :options="options"
            :is-disabled="isDisabled"
            :anchor="input as ComponentPublicInstance | null"
            :failed="failed"
            :total="total"
        >
            <CreateOption v-if="related.optionForm.create" @create="(query) => modals?.create(query)" />
        </Options>
    </Combobox>
    <RelatedModals
        ref="modals"
        :related="related"
        :chosen="value === null ? [] : [optionOf(all, value)]"
        :multiple="false"
        :max-items="null"
        :disabled-options="choice.disabledOptions"
        @saved="(option) => choose(option.value, option)"
        @choose="chooseFromTable"
    />
</template>
