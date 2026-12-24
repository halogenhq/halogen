<script setup lang="ts">
import type { DateTimePicker } from '@halogenhq/core';
import type { ControlEmits, ControlProps } from '@/components/fields/props';
import DesignedPicker from './designed-picker.vue';
import NativePicker from './native-picker.vue';

// The store keeps the record's own value until the user changes it, so saving another field keeps its precision.
const props = defineProps<ControlProps<DateTimePicker>>();
const emit = defineEmits<ControlEmits>();
</script>

<template>
    <component
        :is="component.native ? NativePicker : DesignedPicker"
        v-bind="props"
        @change="(value) => emit('change', value)"
        @blur="emit('blur')"
    />
</template>
