<script setup lang="ts">
import type { IconEntry } from '@halogenhq/core';
import type { IconFormat } from '@halogenhq/core/value-look';
import { computed } from 'vue';
import { IconValue } from '@/components/columns/icon-column';
import { cn } from '@/lib/cn';

const { component, value } = defineProps<{ component: IconEntry; value: unknown }>();

const format = computed<IconFormat>(() => ({ ...component, size: component.size ?? 'lg', labelBooleans: true }));
const items = computed(() => (Array.isArray(value) && !component.boolean && value.length ? value : null));
</script>

<template>
    <div v-if="items" :class="cn('flex items-center gap-2 text-sm text-foreground', component.wrap && 'flex-wrap')">
        <IconValue
            v-for="(item, index) in items"
            :key="index"
            :format="format"
            :value="item"
            :placeholder="component.placeholder"
        />
    </div>
    <div v-else class="flex text-sm text-foreground">
        <IconValue :format="format" :value="value" :placeholder="component.placeholder" />
    </div>
</template>
