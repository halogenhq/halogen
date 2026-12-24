<script setup lang="ts">
import { limitWords, trimEnd } from '@halogenhq/core';
import { computed } from 'vue';
import { Tip } from '@/components/patterns/tip';

// The text cut after its words or characters, with the whole of it in a tooltip.
const { text, words, limit } = defineProps<{ text: string; words?: number | null; limit?: number | null }>();

const cut = computed(() => {
    const kept = words ? limitWords(text, words).text : text;
    const characters = Array.from(kept);
    return limit && characters.length > limit ? `${trimEnd(characters.slice(0, limit).join(''))}…` : kept;
});
</script>

<template>
    <template v-if="cut === text">{{ text }}</template>
    <Tip v-else type="label" :text="text">
        <template #render="{ props, children }">
            <span v-bind="props"><component :is="children" /></span>
        </template>
        {{ cut }}
    </Tip>
</template>
