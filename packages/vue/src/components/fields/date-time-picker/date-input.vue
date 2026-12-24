<script setup lang="ts">
import { DatePickerHint, DatePickerInput } from '@ui-sdk/vue/date-picker';
import GroupControl from '@/components/fields/group-control.vue';

defineOptions({ inheritAttrs: false });

// Shows the locale's format while it is empty, and describes the input with it.
defineProps<{ describedBy?: string; end?: boolean }>();
</script>

<template>
    <DatePickerHint>
        <template #render="{ props: hint, state }">
            <span v-bind="hint" class="sr-only">{{ state.placeholder }}</span>
            <DatePickerInput v-bind="$attrs" :end="end" :placeholder="state.placeholder">
                <!-- The picker describes its input with the hint alone. -->
                <template #render="{ props }">
                    <GroupControl v-bind="props" :aria-describedby="[describedBy, hint.id].filter(Boolean).join(' ')" />
                </template>
            </DatePickerInput>
        </template>
    </DatePickerHint>
</template>
