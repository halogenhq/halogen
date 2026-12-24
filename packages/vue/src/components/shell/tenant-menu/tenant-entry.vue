<script setup lang="ts">
import { colorClass, type Action, type MenuItem } from '@halogenhq/core';
import type { LucideIcon } from '@lucide/vue';
import { computed } from 'vue';
import Icon from '@/components/icon.vue';
import { cn } from '@/lib/cn';
import { ENTRY } from './entry';
import TenantLink from './tenant-link.vue';

const { item, fallback } = defineProps<{ item: MenuItem; fallback?: LucideIcon }>();
const emit = defineEmits<{ run: [action: Action]; visit: [] }>();
const classes = computed(() => cn(ENTRY, item.color && colorClass(item.color, 'text')));
const element = computed(() => {
    if (item.action) return { is: 'button', type: 'button' };
    if (item.openUrlInNewTab) return { is: 'a', href: item.url ?? '', target: '_blank', rel: 'noopener noreferrer' };
    return { is: TenantLink, href: item.url ?? '' };
});

function pick() {
    if (item.action) emit('run', item.action);
    else emit('visit');
}
</script>

<template>
    <li>
        <component v-bind="element" :is="element.is" :class="classes" @click="pick">
            <Icon v-if="item.icon" :name="item.icon" />
            <component :is="fallback" v-else-if="fallback" aria-hidden="true" />
            <span class="truncate">{{ item.label }}</span>
        </component>
    </li>
</template>
