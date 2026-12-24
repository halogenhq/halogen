<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { ComboboxEmpty as RegistryComboboxEmpty } from '@/components/ui/combobox';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();
</script>

<template>
    <RegistryComboboxEmpty :class="cn('px-2 pt-3 pb-1', className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </RegistryComboboxEmpty>
</template>
