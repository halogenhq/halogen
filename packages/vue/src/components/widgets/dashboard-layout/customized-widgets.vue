<script setup lang="ts">
import type { Dashboard, Widget } from '@halogenhq/core';
import {
    customizedSpans,
    glide,
    moveWidget,
    orderWidgets,
    showLastWidget,
    widgetLabel,
} from '@halogenhq/core/dashboard-layout';
import { gridColumns, gridItem } from '@halogenhq/core/grid';
import { announce } from '@ui-sdk/core';
import { computed, nextTick, useId, useTemplateRef, watch } from 'vue';
import NoWidgets from './no-widgets.vue';
import { useArranging } from './use-arranging';
import WidgetMenu from './widget-menu.vue';
import { GridLayout } from '@/components/fields/grid';
import { SortableHandle, SortableInstructions, SortableItem, SortableList } from '@/components/fields/sortable';
import { WidgetCard } from '@/components/widgets/widget';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// The widgets of the dashboard that the user customizes, each with a handle and a menu. What they show stays still, so
// that a finger on a chart opens nothing, and the page asks for no data of theirs again.
const { dashboard } = defineProps<{ dashboard: Dashboard }>();
const t = useTranslator();
const { arrange } = useArranging(() => dashboard);
const instructions = useId();
const root = useTemplateRef('root');
const tracks = computed(() => gridColumns(dashboard.columns));
const placed = computed(() => {
    const spans = customizedSpans(tracks.value, dashboard.widgets);
    return new Map(
        dashboard.widgets.map((widget, index) => [
            widget.name,
            { widget, index, span: gridItem(tracks.value, { columnSpan: spans[index] }, 1) },
        ]),
    );
});
const inOrder = (names: string[]) => names.flatMap((name) => placed.value.get(name) ?? []);

function move(widget: Widget, by: 1 | -1) {
    const total = dashboard.widgets.length;
    const position = dashboard.widgets.indexOf(widget) + 1 + by;
    arrange(moveWidget(widget.name, by));
    announce(t('forms.fields.sortable.drop', { label: widgetLabel(widget), position, total }));
}

function step(commit: () => void) {
    const play = glide(root.value);
    commit();
    void nextTick(play);
}

// An element that moves in the document loses the focus.
watch(
    () => dashboard.widgets,
    () => {
        const play = glide(root.value);
        const focused = document.activeElement;
        void nextTick(() => {
            play();
            if (document.activeElement === document.body && focused?.isConnected) (focused as HTMLElement).focus();
        });
    },
);
watch(
    () => dashboard.widgets.length,
    (count, before) => count === before + 1 && showLastWidget(root.value),
    { flush: 'post' },
);
</script>

<template>
    <NoWidgets v-if="dashboard.widgets.length === 0" />
    <div v-else ref="root" class="max-sm:pt-5 pointer-coarse:pt-5">
        <!-- The first widget's tools stand half above it, under the page's buttons. -->
        <SortableInstructions :id="instructions" />
        <SortableList
            v-slot="{ order }"
            :keys="dashboard.widgets.map(({ name }) => name)"
            orientation="grid"
            preview
            :step="step"
            @reorder="(names) => arrange(orderWidgets(names))"
        >
            <GridLayout :columns="tracks" class="gap-4">
                <SortableItem
                    v-for="{ widget, index, span } in inOrder(order)"
                    :key="widget.name"
                    :value="widget.name"
                    :class="
                        cn(
                            'relative min-w-0 rounded-xl data-dragging:opacity-40 data-dragging:shadow-none data-drag-preview:shadow-lg',
                            span.className,
                        )
                    "
                    :style="span.style"
                >
                    <div
                        class="absolute end-3 top-0 z-1 flex -translate-y-1/2 items-center rounded-lg border bg-popover text-popover-foreground shadow-xs pointer-coarse:gap-4 pointer-coarse:px-2"
                    >
                        <SortableHandle
                            :value="widget.name"
                            :label="widgetLabel(widget)"
                            :instructions="instructions"
                        />
                        <WidgetMenu
                            :dashboard="dashboard"
                            :widget="widget"
                            :is-first="index === 0"
                            :is-last="index === dashboard.widgets.length - 1"
                            @arrange="arrange"
                            @move="(by) => move(widget, by)"
                        />
                    </div>
                    <div inert class="group/still h-full opacity-60 in-data-drag-preview:opacity-100">
                        <WidgetCard :widget="widget" still />
                        <!-- What a widget that draws nothing would leave without a place. -->
                        <p
                            class="hidden h-20 items-center justify-center rounded-xl border border-dashed px-4 text-sm group-has-[section:empty]/still:flex"
                        >
                            {{ widgetLabel(widget) }}
                        </p>
                    </div>
                </SortableItem>
            </GridLayout>
        </SortableList>
    </div>
</template>
