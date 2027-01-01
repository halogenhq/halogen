<script setup lang="ts">
import type { WidgetEmptyState } from '@halogenhq/core';
import { ChartNoAxesColumnIcon } from '@lucide/vue';
import WidgetLink from './widget-link.vue';
import Icon from '@/components/icon.vue';
import { Button } from '@/components/patterns/button';
import EmptyState from '@/components/patterns/empty-state.vue';

defineProps<{ state: WidgetEmptyState }>();
</script>

<template>
    <!-- The widget's own heading is the region's. -->
    <EmptyState :title="state.heading" title-as="p" :description="state.description ?? undefined">
        <template #icon>
            <Icon v-if="state.icon" :name="state.icon" />
            <ChartNoAxesColumnIcon v-else />
        </template>
        <template v-if="state.action" #actions>
            <Button variant="outline">
                <template #render="{ props, children }">
                    <WidgetLink v-bind="props" :href="state.action.url"><component :is="children" /></WidgetLink>
                </template>
                {{ state.action.label }}
            </Button>
        </template>
    </EmptyState>
</template>
