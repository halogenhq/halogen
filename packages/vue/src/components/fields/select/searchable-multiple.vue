<script setup lang="ts">
import { listData } from '@halogenhq/core/choices';
import { Chips, Options, type ListEmits, type ListProps } from '@/components/fields/select-parts';
import { Combobox, useComboboxAnchor } from '@/components/ui/combobox';
import { useListAnnouncement } from '@/lib/use-list-announcement';

const { choice } = defineProps<ListProps>();
const emit = defineEmits<ListEmits>();
const announcement = useListAnnouncement();
const anchor = useComboboxAnchor();
const isDisabled = (key: string) => choice.disabledOptions.includes(key);
</script>

<template>
    <Combobox
        multiple
        :announcement="announcement"
        :items="listData(choice, isDisabled)"
        :item-to-label="choice.label"
        :max-selected="choice.maxItems ?? undefined"
        :name="choice.name"
        :required="choice.required"
        :disabled="choice.disabled"
        :read-only="choice.readOnly"
        :value="value"
        @value-change="(keys: string[]) => emit('change', keys)"
    >
        <Chips
            ref="anchor"
            :choice="choice"
            :label="choice.label"
            @reorder="(keys) => emit('change', keys)"
            @blur="emit('blur')"
        />
        <Options :choice="choice" :options="choice.options" :is-disabled="isDisabled" :anchor="anchor" />
    </Combobox>
</template>
