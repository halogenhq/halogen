<script lang="ts">
import { lazyPart } from '@/lib/lazy';

const ChartControls = lazyPart(() => import('@/components/widgets/chart/chart-controls.vue'));
const ChartKey = lazyPart(() => import('@/components/widgets/chart/chart-key.vue'));
</script>

<script setup lang="ts">
import { BAND_FOLDS_BELOW, type Chart, type Widget, widgetError, widgetProp } from '@halogenhq/core';
import { usePage } from '@inertiajs/vue3';
import { ChevronDownIcon } from '@lucide/vue';
import { computed, inject, ref, useId, type ComponentPublicInstance } from 'vue';
import { Button } from '@/components/patterns/button';
import PartSuspense from '@/components/suspense.vue';
import { COUNTS_PLACE } from '@/components/table/late-props';
import { Card } from '@/components/ui/card';
import WhenShown from '@/components/when-shown.vue';
import BandChart from '@/components/widgets/band-chart.vue';
import { Loading, Poll, useFold } from '@/components/widgets/widget';
import { useTranslator } from '@/lib/i18n';
import { useIsBelow } from '@/lib/use-breakpoint';

// A list's counts beside its chart, on one card. The list, which knows its tabs, draws the counts into the place that
// the page provides (`COUNTS_PLACE`). Folded, the chart leaves its title and the counts go back to the tabs, but on a
// phone, where they are the tabs.
const { widget } = defineProps<{ widget: Widget }>();

const t = useTranslator();
const phone = useIsBelow('sm');
const { shown, toggle } = useFold(BAND_FOLDS_BELOW);
const withData = ref(false);
const id = useId();
const title = useId();
const page = usePage();
const prop = computed(() => widgetProp(widget.name));
const data = computed(() => {
    const held = page.props[prop.value];
    return widgetError(held) === undefined ? (held as Chart | undefined) : undefined;
});
// The band folds as a whole, so its chart has no toggle of its own.
const controlled = computed(() => data.value && { ...data.value, collapsible: undefined });

const place = inject(COUNTS_PLACE, undefined);
const setPlace = (element: Element | ComponentPublicInstance | null) => {
    if (place) place.value = element as HTMLElement | null;
};

const toggleLabel = computed(() => {
    const headings = widget.heading;
    if (!headings) return t(shown.value ? 'widgets.hide_unnamed' : 'widgets.show_unnamed');
    return t(shown.value ? 'widgets.hide' : 'widgets.show', { headings });
});
</script>

<template>
    <Card data-halogen-card="" class="@container/band gap-0 py-0">
        <div class="flex flex-col @5xl/band:flex-row">
            <div
                v-if="phone || shown"
                :ref="setPlace"
                class="flex min-h-18.25 shrink-0 border-b sm:min-h-14.25 @5xl/band:w-66 @5xl/band:border-e @5xl/band:border-b-0"
            />
            <section
                :aria-labelledby="widget.heading ? title : undefined"
                :data-halogen-widget="widget.name"
                class="flex min-w-0 flex-1 flex-col gap-2 px-4 py-2 sm:py-3"
            >
                <Poll v-if="widget.pollingInterval != null" :prop="prop" :interval="widget.pollingInterval" />
                <div class="flex min-w-0 flex-wrap items-center gap-x-4 gap-y-1">
                    <h2 v-if="widget.heading" :id="title" class="min-w-0 truncate text-sm font-medium">
                        {{ widget.heading }}
                    </h2>
                    <PartSuspense v-if="shown && data">
                        <ChartKey :data="data" :heading="widget.heading" />
                    </PartSuspense>
                    <div class="ms-auto flex shrink-0 items-center gap-1">
                        <template v-if="shown && controlled">
                            <PartSuspense>
                                <ChartControls
                                    :data="controlled"
                                    :name="widget.name"
                                    :prop="prop"
                                    :heading="widget.heading"
                                    open
                                />
                            </PartSuspense>
                            <Button variant="ghost" size="sm" :aria-expanded="withData" @click="withData = !withData">
                                {{ t(withData ? 'widgets.chart.hide_data' : 'widgets.chart.data') }}
                            </Button>
                        </template>
                        <Button
                            variant="ghost"
                            size="sm"
                            :aria-expanded="shown"
                            :aria-controls="shown ? id : undefined"
                            :aria-label="toggleLabel"
                            class="-me-2.5"
                            @click="toggle"
                        >
                            {{ t(shown ? 'widgets.fold' : 'widgets.unfold') }}
                            <ChevronDownIcon
                                aria-hidden="true"
                                data-icon="inline-end"
                                :class="shown ? 'rotate-180' : undefined"
                            />
                        </Button>
                    </div>
                </div>
                <p v-if="shown && widget.description" class="text-sm text-muted-foreground">
                    {{ widget.description }}
                </p>
                <div v-if="shown" :id="id">
                    <WhenShown v-if="widget.whenVisible" :prop="prop">
                        <BandChart :widget="widget" :prop="prop" :with-data="withData" />
                        <template #fallback><Loading :widget="widget" chart-size="band" /></template>
                    </WhenShown>
                    <BandChart v-else :widget="widget" :prop="prop" :with-data="withData" />
                </div>
            </section>
        </div>
    </Card>
</template>
