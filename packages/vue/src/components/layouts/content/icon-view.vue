<script setup lang="ts">
import type { IconPrime } from '@halogenhq/core';
import { computed } from 'vue';
import Icon from '@/components/icon.vue';
import { NameTip } from '@/components/patterns/tip';
import { cn } from '@/lib/cn';
import { textColor } from './text-color';

// Screen readers name it by its label, and pass over one without.
const { component } = defineProps<{ component: IconPrime }>();
const drawn = computed(() => cn('size-5', textColor(component.color)));
</script>

<template>
    <NameTip v-if="component.label" :name="component.label">
        <template #render="{ props, children }">
            <span v-bind="props" role="img" class="inline-flex"><component :is="children" /></span>
        </template>
        <Icon :name="component.icon" aria-hidden="true" :class="drawn" />
    </NameTip>
    <Icon v-else :name="component.icon" aria-hidden="true" :class="drawn" />
</template>
