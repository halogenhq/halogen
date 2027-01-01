<script setup lang="ts">
import type { Tab, Tabs as TabsComponent } from '@halogenhq/core';
import { computed, useTemplateRef, watchPostEffect, type ComponentPublicInstance } from 'vue';
import Icon from '@/components/icon.vue';
import StatusBadge from '@/components/patterns/status-badge.vue';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';
import { useIsBelow } from '@/lib/use-breakpoint';
import { focusRevealed, mayReveal } from '@/lib/use-open-on-invalid';
import { useQueryKey } from '@/lib/use-query-key';
import { useSelectedTabInView } from '@/lib/use-selected-tab-in-view';

// The URL's `tab` wins over the tab that the user last opened, which a tab set that `persistTab`s keeps, and that one
// over the `activeTab`. Every tab stays mounted, so that its fields still submit, and the tab of the first control that
// fails the browser's validation opens, so that the browser can show it.
const { component, tabs } = defineProps<{
    component: TabsComponent;
    tabs: { tab: Tab; errors: number; count?: number }[];
    contained?: boolean;
}>();
defineSlots<{ tab: (scope: { tab: Tab }) => unknown }>();
const t = useTranslator();
const keys = computed(() => tabs.map(({ tab }) => tab.key));
const { open, setOpen } = useQueryKey('tab', keys, {
    fallback: component.activeTab,
    remember: component.persistTab ? `tabs:${keys.value.join(',')}` : null,
});
const narrow = useIsBelow('md');
const vertical = computed(() => !!component.vertical && !narrow.value);
const root = useTemplateRef<ComponentPublicInstance>('root');
const list = useTemplateRef<ComponentPublicInstance>('list');
useSelectedTabInView(() => elementOf(list.value), open);

const shown = computed(() =>
    tabs.map(({ tab, errors, count }) => ({
        tab,
        errors,
        badge: errors > 0 ? undefined : (tab.badge ?? (count !== undefined ? String(count) : undefined)),
        // Named "Profile, 1 error", so that the count reads apart from the label.
        name: errors > 0 ? t('forms.layouts.tab_errors', { label: tab.label, count: errors }) : undefined,
    })),
);

watchPostEffect((onCleanup) => {
    const element = elementOf(root.value);
    if (!element) return;
    // The browser reports every invalid control in turn, then focuses the first, so only the first one's tab opens.
    // It runs microtasks between the reports, which are one task, so the next task ends the round.
    let reported = false;
    const reveal = (event: Event) => {
        const control = event.target as HTMLInputElement;
        if (reported || !mayReveal(control)) return;
        reported = true;
        setTimeout(() => (reported = false));
        const panels = [...element.querySelectorAll<HTMLElement>('[data-tab]')];
        const key = panels.find((panel) => panel.contains(control))?.dataset.tab;
        if (key === undefined || key === open.value) return;
        setOpen(key);
        focusRevealed(control);
    };
    element.addEventListener('invalid', reveal, true);
    onCleanup(() => element.removeEventListener('invalid', reveal, true));
});
</script>

<template>
    <Tabs
        ref="root"
        :value="open"
        :orientation="vertical ? 'vertical' : 'horizontal'"
        :data-contained="contained || undefined"
        :class="contained ? 'gap-4 data-vertical:flex-row' : undefined"
        @value-change="(value: string | null) => value !== null && setOpen(value)"
    >
        <!-- The builder takes no label for its tabs, so they are named as Filament names an unlabeled set. The selected
        tab's bar hangs under it, which the scrolling list keeps room for rather than clip. -->
        <TabsList
            ref="list"
            variant="line"
            :aria-label="t('forms.layouts.tabs')"
            :class="
                vertical
                    ? 'shrink-0'
                    : '-ms-1 max-w-full justify-start overflow-x-auto supports-[animation-timeline:scroll()]:scroll-fade-x pb-1.5 group-data-horizontal/tabs:h-auto'
            "
        >
            <TabsTrigger
                v-for="{ tab, errors, badge, name } in shown"
                :key="tab.key"
                :value="tab.key"
                :aria-label="name"
            >
                <Icon v-if="tab.icon" :name="tab.icon" />
                {{ tab.label }}
                <!-- Named "Beats 3", apart from the label; the flex layout drops the space. -->
                <template v-if="badge !== undefined">
                    {{ ' ' }}
                    <StatusBadge :color="tab.badgeColor ?? undefined">{{ badge }}</StatusBadge>
                </template>
                <StatusBadge v-if="errors > 0" aria-hidden="true" color="danger">{{ errors }}</StatusBadge>
            </TabsTrigger>
        </TabsList>
        <TabsContent
            v-for="{ tab } in tabs"
            :key="tab.key"
            :value="tab.key"
            :data-tab="tab.key"
            keep-mounted
            class="min-w-0"
        >
            <slot name="tab" :tab="tab" />
        </TabsContent>
    </Tabs>
</template>
