<script setup lang="ts">
import { computed, type HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';
import InPageHeader from './in-page-header.vue';

// No landmark: the bar above the page is the page's banner.
const {
    title,
    description,
    headingProps = {},
    class: className,
} = defineProps<{
    title?: string;
    description?: string;
    // Such as the id and the ref that the layout focuses after a visit.
    headingProps?: Record<string, unknown>;
    class?: HTMLAttributes['class'];
}>();
const slots = defineSlots<{
    breadcrumbs?: () => unknown;
    title?: () => unknown;
    description?: () => unknown;
    actions?: () => unknown;
    filters?: () => unknown;
    beforeHeading?: () => unknown;
    afterHeading?: () => unknown;
}>();

const heading = computed(() => ({
    ...headingProps,
    class: cn(
        'min-w-0 self-center text-[1.75rem]/8.5 font-semibold tracking-tight wrap-anywhere outline-none sm:text-3xl',
        headingProps.class as string,
    ),
}));
// The filters of a page without actions take the place of them, on the title's line where it has the room.
const joins = () => !!slots.filters && !slots.actions;
const hasDescription = () => !!description || !!slots.description;
</script>

<template>
    <div :class="cn('flex min-w-0 flex-col gap-1', className)">
        <slot name="breadcrumbs" />
        <slot name="beforeHeading" />
        <!-- The actions' share of the row is the same however many fit, since their toolbar measures it. -->
        <div :class="cn(joins() && 'flex min-w-0 flex-wrap items-center justify-between gap-x-6 gap-y-3')">
            <div
                :class="
                    cn(
                        'grid min-w-0 gap-x-4 gap-y-0.5 sm:gap-y-1',
                        $slots.actions &&
                            'grid-cols-[minmax(0,1fr)_fit-content(50%)] sm:grid-cols-[minmax(0,max-content)_minmax(min(var(--actions-width,30%),70%),1fr)]',
                    )
                "
            >
                <h1 v-bind="heading">
                    <bdi><slot name="title">{{ title }}</slot></bdi>
                </h1>
                <!--
                    Level with a title of one line and its description, and there too beside a title that wraps, so that
                    the links to the next record keep their place. A phone has no room for the menu beside the tools
                    that arrange a dashboard.
                -->
                <div
                    v-if="$slots.actions"
                    data-slot="page-actions"
                    :class="
                        cn(
                            'flex max-w-full min-w-0 items-center justify-end gap-2 flex-wrap empty:hidden sm:col-start-2 sm:row-span-2 sm:row-start-1 sm:self-start [&>[role=group]]:min-w-0 [&>[role=group]]:flex-auto sm:[&>[role=group]]:basis-(--toolbar-width) [&>[role=group]]:justify-end max-sm:has-data-customizing:**:data-toolbar-more:hidden',
                            hasDescription() && 'sm:min-h-15',
                        )
                    "
                >
                    <InPageHeader><slot name="actions" /></InPageHeader>
                </div>
                <p
                    v-if="hasDescription()"
                    class="col-span-full text-sm text-pretty text-muted-foreground sm:col-span-1 sm:col-start-1"
                >
                    <slot name="description">{{ description }}</slot>
                </p>
            </div>
            <div v-if="joins()" class="max-w-full min-w-0"><slot name="filters" /></div>
        </div>
        <slot name="afterHeading" />
        <div v-if="$slots.filters && !joins()" class="min-w-0 pt-3"><slot name="filters" /></div>
    </div>
</template>
