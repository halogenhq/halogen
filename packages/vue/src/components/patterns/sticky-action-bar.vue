<script setup lang="ts">
import { watchStuck } from '@halogenhq/core';
import { onMounted, onUnmounted, useTemplateRef, type HTMLAttributes } from 'vue';
import { Card } from '@/components/ui/card';
import { cn } from '@/lib/cn';

// The buttons come main one first, which the end of the window's bar shows on a phone, where it takes the room that the
// others leave. The order of the focus, and the button that Enter in a field presses, stay the same.
const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const bar = useTemplateRef('bar');
let stop: (() => void) | undefined;
onMounted(() => (stop = watchStuck(bar.value!)));
onUnmounted(() => stop?.());
</script>

<template>
    <div ref="bar" data-sticky-action-bar="" class="group/bar sticky-action-bar">
        <Card
            size="sm"
            :class="
                cn(
                    'flex-row flex-wrap items-center gap-2 overflow-visible px-(--card-spacing) group-data-stuck/bar:shadow-lg max-sm:flex-row-reverse max-sm:rounded-none max-sm:bg-transparent max-sm:p-0 max-sm:shadow-none! max-sm:ring-0 max-sm:*:data-[slot=button]:grow max-sm:*:data-[slot=button]:first:grow-999',
                    className,
                )
            "
        >
            <slot />
        </Card>
    </div>
</template>
