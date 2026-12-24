<script setup lang="ts">
import { computed } from 'vue';
import { THEMES, type ChartConfig } from './context';

const { id, config } = defineProps<{ id: string; config: ChartConfig }>();

const css = computed(() => {
    const colors = Object.entries(config).filter(([, item]) => item.theme ?? item.color);
    if (!colors.length) return undefined;

    return (Object.keys(THEMES) as (keyof typeof THEMES)[])
        .map((theme) => {
            const lines = colors.map(([key, item]) => `  --color-${key}: ${item.theme?.[theme] ?? item.color};`);
            return `${THEMES[theme]} [data-chart=${id}] {\n${lines.join('\n')}\n}`;
        })
        .join('\n');
});
</script>

<template>
    <component :is="'style'" v-if="css">{{ css }}</component>
</template>
