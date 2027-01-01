<script setup lang="ts">
import type { SelectOption } from '@halogenhq/core';
import type { SelectChoice } from '@halogenhq/core/choices';
import { computed, type ComponentPublicInstance } from 'vue';
import { ComboboxEmpty, ComboboxNote } from '@/components/patterns/combobox-empty';
import {
    ComboboxContent,
    ComboboxGroup,
    ComboboxItem,
    ComboboxLabel,
    ComboboxList,
    ComboboxSeparator,
} from '@/components/ui/combobox';
import { useTranslator } from '@/lib/i18n';
import OptionContent from './option-content.vue';

// A combobox's list, which the combobox filters as the user types or a relationship's search has filtered, says why it
// shows no option, and under it how many of the server's records show, as the next page loads on scrolling. The default
// slot ends the list, with the option that creates a record from what the user typed.
const { choice, options } = defineProps<{
    choice: SelectChoice;
    options: SelectOption[];
    isDisabled: (key: string) => boolean;
    anchor: HTMLElement | ComponentPublicInstance | null;
    failed?: boolean;
    // How many records the server's search finds, when it sends them a page at a time.
    total?: number;
}>();
const t = useTranslator();
const groups = computed(() => choice.groups ?? [{ label: '', items: options }]);
const isPictured = computed(() => options.some(({ image }) => image));
</script>

<template>
    <ComboboxContent :anchor="anchor" :side="choice.side">
        <ComboboxEmpty v-slot="{ state }">
            {{ state.loading ? choice.messages.loading : failed ? choice.messages.failed : choice.messages.empty }}
        </ComboboxEmpty>
        <ComboboxList>
            <template v-for="(group, index) in groups" :key="group.label || index">
                <template v-if="group.label === ''">
                    <ComboboxSeparator v-if="index > 0" />
                    <ComboboxItem
                        v-for="option in group.items"
                        :key="option.value"
                        :value="option.value"
                        :label="option.label"
                        :disabled="isDisabled(option.value)"
                    >
                        <OptionContent :option="option" :is-pictured="isPictured" />
                    </ComboboxItem>
                </template>
                <ComboboxGroup v-else>
                    <ComboboxLabel>{{ group.label }}</ComboboxLabel>
                    <ComboboxItem
                        v-for="option in group.items"
                        :key="option.value"
                        :value="option.value"
                        :label="option.label"
                        :disabled="isDisabled(option.value)"
                    >
                        <OptionContent :option="option" :is-pictured="isPictured" />
                    </ComboboxItem>
                </ComboboxGroup>
            </template>
            <slot />
        </ComboboxList>
        <ComboboxNote v-if="failed && options.length > 0">{{ choice.messages.failed }}</ComboboxNote>
        <ComboboxNote v-if="!failed && total !== undefined && total > options.length" v-slot="{ state }">
            {{ state.loading ? null : t('forms.fields.select.showing', { count: state.count, total }) }}
        </ComboboxNote>
    </ComboboxContent>
</template>
