<script setup lang="ts">
import { onMounted, onBeforeUnmount, ref, useTemplateRef, watch } from 'vue';
import { Tip } from '@/components/patterns/tip';

// Only cut text has a tooltip, since the rest shows whole.
const { of } = defineProps<{
    // What the line shows, which it measures again once this changes.
    of: unknown;
}>();

const line = useTemplateRef('line');
const cut = ref(false);
const measure = () => {
    const element = line.value;
    if (element) cut.value = element.scrollWidth > element.clientWidth;
};

let observer: ResizeObserver | undefined;
onMounted(() => {
    observer = new ResizeObserver(measure);
    observer.observe(line.value!);
    measure();
});
onBeforeUnmount(() => observer?.disconnect());
watch(() => of, measure, { flush: 'post' });
</script>

<template>
    <span ref="line" class="block truncate">
        <Tip v-if="cut" type="label" class="cursor-default">
            <template #render="{ props, children }">
                <span v-bind="props"><component :is="children" /></span>
            </template>
            <template #text><slot /></template>
            <slot />
        </Tip>
        <slot v-else />
    </span>
</template>
