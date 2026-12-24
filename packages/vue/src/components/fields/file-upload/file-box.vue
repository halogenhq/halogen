<script setup lang="ts">
import { Item } from '@/components/ui/item';

// A file's place in the list.
defineProps<{ layout: string }>();
</script>

<template>
    <li v-if="layout === 'avatar'" class="relative size-18 shrink-0"><slot /></li>
    <Item v-else variant="outline" :size="layout === 'grid' ? 'xs' : 'sm'">
        <template #render="{ props, children }">
            <li v-bind="props"><component :is="children" /></li>
        </template>
        <slot />
    </Item>
</template>
