<script setup lang="ts">
import { useId } from 'vue';

const { title } = defineProps<{ title?: string }>();
const id = useId();
</script>

<template>
    <section v-if="title" :aria-labelledby="id" class="flex flex-col gap-3">
        <h2 :id="id" class="text-sm font-medium wrap-anywhere text-muted-foreground">{{ title }}</h2>
        <slot />
    </section>
    <slot v-else />
</template>
