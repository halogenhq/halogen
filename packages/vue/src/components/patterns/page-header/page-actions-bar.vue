<script setup lang="ts">
import { cn } from '@/lib/cn';
import { provideActionsBar } from './context';
import InPageHeader from './in-page-header.vue';

// The same actions in a bar at the bottom of a phone's window, within the thumb's reach: at their own width once the
// title has scrolled away, or as a dock that is always there, whose main action fills it. A form's own bar, which holds
// the page's save, takes its place.
const { isDock = false } = defineProps<{ isDock?: boolean }>();
provideActionsBar();
</script>

<template>
    <div
        data-page-actions-bar=""
        :class="
            cn(
                'fixed inset-x-0 bottom-0 z-20 flex flex-wrap items-center justify-end gap-2 border-t bg-background px-3 pt-2.5 pb-[calc(env(safe-area-inset-bottom)+(--spacing(2.5)))] empty:hidden [:root:has([data-sticky-action-bar])_&]:hidden',
                isDock
                    ? '[&_[data-toolbar-primary]]:min-w-0 [&_[data-toolbar-primary]]:flex-1 [&_[data-toolbar-primary]>*]:flex-1 [&>[role=group]]:grow [&>[role=group]]:basis-40'
                    : '[&>[role=group]]:justify-end',
            )
        "
    >
        <InPageHeader><slot /></InPageHeader>
    </div>
</template>
