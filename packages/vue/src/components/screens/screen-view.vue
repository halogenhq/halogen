<script lang="ts">
// From the container's `2xl` up, a half takes three of six tracks, and a third two from `4xl`.
const WIDTHS = {
    full: 'col-span-full',
    half: 'col-span-full @2xl:col-span-3',
    third: 'col-span-full @2xl:col-span-3 @4xl:col-span-2',
};
</script>

<script setup lang="ts">
import type { ScreenView } from '@halogenhq/core';
import { cn } from '@/lib/cn';
import ScreenPart from './screen-part.vue';

// A screen's parts in the order that it gives them, each with the data that its own URL answers. A part that names
// something gone or closed to the viewer comes as a notice, in its place. An answer stacks them on its card, and a
// table's rows are the card's own lines.
const { view, place } = defineProps<{
    view: ScreenView;
    // On its own page, under the page's title, or in an answer, under the screen's title in a message.
    place: 'page' | 'answer';
}>();
</script>

<template>
    <template v-if="place === 'answer'">
        <!-- A table's records start with a rule of their own. -->
        <div
            v-for="(part, index) in view.parts"
            :key="index"
            :class="
                cn(
                    'min-w-0',
                    (part.type !== 'table' || part.heading) && 'border-t',
                    part.type !== 'table' && 'px-4 py-3',
                )
            "
        >
            <ScreenPart :part="part" :index="index" :place="place" />
        </div>
    </template>
    <div v-else class="@container">
        <div class="grid grid-cols-1 gap-4 max-sm:gap-3 @2xl:grid-cols-6">
            <div v-for="(part, index) in view.parts" :key="index" :class="cn('min-w-0', WIDTHS[part.width ?? 'full'])">
                <ScreenPart :part="part" :index="index" :place="place" />
            </div>
        </div>
    </div>
</template>
