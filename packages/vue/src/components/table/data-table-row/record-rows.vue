<script setup lang="ts">
import { TableBody } from '@/components/ui/table';
import { useNavigation } from '@/lib/use-row-navigation';
import { Root } from './parts';

const { hasBranches } = defineProps<{ hasBranches?: boolean }>();
defineEmits<{ rowToggle: [key: string]; branchToggle: [key: string, open: boolean] }>();
// Core's `rows` moves the keyboard along the rows. The shortcut sheet lists its keys while the table shows.
useNavigation('rows');
useNavigation('branches', () => !!hasBranches);
</script>

<template>
    <Root
        @row-toggle="(key) => $emit('rowToggle', key)"
        @branch-toggle="(key, open) => $emit('branchToggle', key, open)"
    >
        <template #render="{ props, children }">
            <TableBody v-bind="props"><component :is="children" /></TableBody>
        </template>
        <slot />
    </Root>
</template>
