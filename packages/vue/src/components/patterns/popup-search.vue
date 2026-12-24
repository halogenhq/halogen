<script setup lang="ts">
import { ComboboxInput } from '@/components/ui/combobox';

// The search at the top of a combobox's popup. A sheet moves the input alone into its header.
const {
    label,
    placeholder,
    autofocus = true,
} = defineProps<{ label: string; placeholder: string; autofocus?: boolean }>();
</script>

<template>
    <ComboboxInput
        :autofocus="autofocus"
        :show-trigger="false"
        :aria-label="label"
        :placeholder="placeholder"
        class="group-data-[presentation=sheet]/combobox-content:hidden"
    />
</template>
