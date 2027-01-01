<script setup lang="ts">
import type { SelectChoice } from '@halogenhq/core/choices';
import { computed } from 'vue';
import { SelectGroup, SelectItem, SelectLabel, SelectSeparator } from '@/components/ui/select';
import OptionContent from './option-content.vue';

const { choice } = defineProps<{ choice: SelectChoice; isDisabled: (key: string) => boolean }>();
const groups = computed(() => choice.groups ?? [{ label: '', items: choice.options }]);
const isPictured = computed(() => choice.options.some(({ image }) => image));
</script>

<template>
    <SelectItem v-if="choice.options.length === 0" value="" disabled>{{ choice.messages.empty }}</SelectItem>
    <template v-for="(group, index) in groups" v-else :key="group.label || index">
        <template v-if="group.label === ''">
            <SelectSeparator v-if="index > 0" />
            <SelectItem
                v-for="option in group.items"
                :key="option.value"
                :value="option.value"
                :disabled="isDisabled(option.value)"
            >
                <OptionContent :option="option" :is-pictured="isPictured" />
            </SelectItem>
        </template>
        <SelectGroup v-else class="p-0 not-first:mt-1.5">
            <SelectLabel>{{ group.label }}</SelectLabel>
            <SelectItem
                v-for="option in group.items"
                :key="option.value"
                :value="option.value"
                :disabled="isDisabled(option.value)"
            >
                <OptionContent :option="option" :is-pictured="isPictured" />
            </SelectItem>
        </SelectGroup>
    </template>
</template>
