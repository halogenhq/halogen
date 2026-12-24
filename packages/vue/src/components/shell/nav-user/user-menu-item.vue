<script setup lang="ts">
import { colorClass, isPanelUrl, type Action, type MenuItem } from '@halogenhq/core';
import { Link } from '@inertiajs/vue3';
import { computed } from 'vue';
import Icon from '@/components/icon.vue';
import { DropdownMenuItem } from '@/components/ui/dropdown-menu';
import { usePanel } from '@/lib/panel-context';

const { item } = defineProps<{ item: MenuItem }>();
const emit = defineEmits<{ run: [action: Action] }>();
const panel = usePanel();
const isDestructive = computed(() => item.color === 'danger');
const url = computed(() => item.url ?? '');
</script>

<template>
    <DropdownMenuItem
        :variant="isDestructive ? 'destructive' : undefined"
        :class="item.color && !isDestructive ? colorClass(item.color, 'text') : undefined"
        @click="item.action && emit('run', item.action)"
    >
        <template v-if="!item.action" #render="{ props, children }">
            <a v-if="item.openUrlInNewTab" :href="url" target="_blank" rel="noopener noreferrer" v-bind="props"
                ><component :is="children"
            /></a>
            <Link v-else-if="isPanelUrl(url, panel.path)" :href="url" v-bind="props">
                <component :is="children" />
            </Link>
            <a v-else :href="url" v-bind="props"><component :is="children" /></a>
        </template>
        <Icon v-if="item.icon" :name="item.icon" />
        {{ item.label }}
    </DropdownMenuItem>
</template>
