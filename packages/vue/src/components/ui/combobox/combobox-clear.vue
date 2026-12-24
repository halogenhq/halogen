<script setup lang="ts">
import { XIcon } from '@lucide/vue';
import { ComboboxClear as ComboboxClearPrimitive } from '@ui-sdk/vue/combobox';
import type { HTMLAttributes } from 'vue';
import { InputGroupButton } from '@/components/ui/input-group';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const iconClasses = 'pointer-events-none';
</script>

<template>
    <ComboboxClearPrimitive :class="cn(className)">
        <template #render="{ props, children }">
            <InputGroupButton variant="ghost" size="icon-xs" v-bind="props">
                <component :is="children" />
            </InputGroupButton>
        </template>
        <XIcon :class="iconClasses" aria-hidden="true" />
    </ComboboxClearPrimitive>
</template>
