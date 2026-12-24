<script setup lang="ts">
import { XIcon } from '@lucide/vue';
import { ComboboxChipRemove } from '@ui-sdk/vue/combobox';
import { Button } from '@/components/patterns/button';

// The button that removes a combobox's chip, named for the chip in the panel's language, in place of the registry
// chip's own (`:show-remove="false"`), whose name is English.
const { label } = defineProps<{ label: string }>();
</script>

<template>
    <ComboboxChipRemove class="-ms-1 opacity-50 hover:opacity-100" :aria-label="label">
        <template #render="{ props, children }">
            <Button variant="ghost" size="icon-xs" v-bind="props"><component :is="children" /></Button>
        </template>
        <XIcon aria-hidden="true" class="pointer-events-none" />
    </ComboboxChipRemove>
</template>
