<script setup lang="ts">
import { TableBody } from '@/components/ui/table';
import { useNavigation } from '@/lib/use-row-navigation';
import { Root } from './parts';

// Core's `rows` moves the keyboard along the rows. The shortcut sheet lists its keys while the table shows.
useNavigation('rows');
defineEmits<{ rowToggle: [key: string] }>();
</script>

<template>
    <Root @row-toggle="(key) => $emit('rowToggle', key)">
        <template #render="{ props, children }">
            <TableBody v-bind="props"><component :is="children" /></TableBody>
        </template>
        <slot />
    </Root>
</template>
