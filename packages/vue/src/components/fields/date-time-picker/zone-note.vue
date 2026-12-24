<script setup lang="ts">
import { Tip } from '@/components/patterns/tip';

defineProps<{ id: string; offset: { name: string; offset: string } }>();
</script>

<template>
    <Tip type="label" :text="offset.name" class="shrink-0 text-sm whitespace-nowrap text-muted-foreground">
        <template #render="{ props, children }">
            <span v-bind="props" :id="id"><component :is="children" /></span>
        </template>
        {{ offset.offset }}
    </Tip>
</template>
