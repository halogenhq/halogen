<script setup lang="ts">
import { listData } from '@halogenhq/core/choices';
import { useTemplateRef, type ComponentPublicInstance } from 'vue';
import {
    Options,
    SearchInput,
    useSelectedLabel,
    type SingleEmits,
    type SingleProps,
} from '@/components/fields/select-parts';
import { Combobox } from '@/components/ui/combobox';
import { useListAnnouncement } from '@/lib/use-list-announcement';

const { choice } = defineProps<SingleProps>();
const emit = defineEmits<SingleEmits>();
const announcement = useListAnnouncement();
const search = useTemplateRef('search');
const selected = useSelectedLabel(() => search.value?.input());
const isDisabled = (key: string) => choice.disabledOptions.includes(key);
</script>

<template>
    <Combobox
        :announcement="announcement"
        :items="listData(choice, isDisabled)"
        :item-to-label="choice.label"
        :name="choice.name"
        :required="choice.required"
        :disabled="choice.disabled"
        :read-only="choice.readOnly"
        :value="value"
        @value-change="(key: string | null) => emit('change', key)"
        @open-change="selected.onOpenChange"
        @open-change-complete="selected.onOpenChangeComplete"
    >
        <SearchInput ref="search" :choice="choice" @blur="emit('blur')" />
        <Options
            :choice="choice"
            :options="choice.options"
            :is-disabled="isDisabled"
            :anchor="search as ComponentPublicInstance | null"
        />
    </Combobox>
</template>
