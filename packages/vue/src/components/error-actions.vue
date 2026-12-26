<script setup lang="ts">
import type { WayOn } from '@halogenhq/core/error-page';
import PanelLink from '@/components/panel-link.vue';
import { Button } from '@/components/patterns/button';

defineProps<{ ways: WayOn[] }>();
const variantOf = (index: number) => (index === 0 ? 'default' : 'outline');
const leave = (to: 'back' | 'reload') => (to === 'back' ? window.history.back() : window.location.reload());
</script>

<template>
    <div class="flex flex-wrap gap-2">
        <template v-for="(way, index) in ways" :key="way.to">
            <Button v-if="way.to === 'panel'" :variant="variantOf(index)" class="max-w-full">
                <template #render="{ props, children }">
                    <PanelLink :href="way.url" v-bind="props"><component :is="children" /></PanelLink>
                </template>
                <span class="truncate">{{ way.label }}</span>
            </Button>
            <Button v-else-if="way.to === 'login'" :variant="variantOf(index)">
                <template #render="{ props, children }">
                    <a :href="way.url" v-bind="props"><component :is="children" /></a>
                </template>
                {{ way.label }}
            </Button>
            <Button v-else :variant="variantOf(index)" @click="leave(way.to)">{{ way.label }}</Button>
        </template>
    </div>
</template>
