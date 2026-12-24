<script setup lang="ts">
import { shallowRef, watchPostEffect, type ComponentPublicInstance } from 'vue';
import { Button } from '@/components/patterns/button';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';

// Loads the column's next records as it scrolls into view.
const { loading } = defineProps<{ label: string; loading: boolean }>();
const emit = defineEmits<{ more: [] }>();
const t = useTranslator();
const button = shallowRef<HTMLElement | null>(null);
const setButton = (drawn: ComponentPublicInstance | Element | null) => (button.value = elementOf(drawn));

watchPostEffect((onCleanup) => {
    if (loading || !button.value) return;
    const observer = new IntersectionObserver(
        (entries) => {
            if (entries.at(-1)!.isIntersecting) emit('more');
        },
        // Before the user reaches the end of the column, which scrolls on its own.
        { root: button.value.parentElement, rootMargin: '0px 0px 25% 0px' },
    );
    observer.observe(button.value);
    onCleanup(() => observer.disconnect());
});
</script>

<template>
    <Button :ref="setButton" variant="ghost" size="sm" :aria-label="label" :disabled="loading" @click="emit('more')">
        {{ t('table.board.more') }}
    </Button>
</template>
