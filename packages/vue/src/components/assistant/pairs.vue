<script setup lang="ts">
import type { ChangeParts } from '@halogenhq/core/activity';
import PartsOfChange from '@/components/activity-timeline/parts-of-change.vue';

// Short labels beside their values, as wide as the longest label, up to half of the row.
const { pairs } = defineProps<{ pairs: { name: string; label: string; value: string | ChangeParts }[] }>();
</script>

<template>
    <dl class="grid grid-cols-[fit-content(50%)_1fr] gap-x-3 gap-y-1">
        <div v-for="{ name, label, value } in pairs" :key="name" class="contents">
            <dt class="wrap-anywhere text-muted-foreground">{{ label }}</dt>
            <dd class="min-w-0 wrap-anywhere whitespace-pre-wrap text-foreground">
                <template v-if="typeof value === 'string'">{{ value }}</template>
                <PartsOfChange v-else :parts="value" />
            </dd>
        </div>
    </dl>
</template>
