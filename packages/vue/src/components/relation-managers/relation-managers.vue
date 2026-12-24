<script setup lang="ts">
import type { NavigationBadge, RelationManagerTab, Resource, ResourceRecord } from '@halogenhq/core';
import { usePage } from '@inertiajs/vue3';
import { computed, ref, useTemplateRef } from 'vue';
import Icon from '@/components/icon.vue';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';
import { useQueryKey } from '@/lib/use-query-key';
import { useSelectedTabInView } from '@/lib/use-selected-tab-in-view';
import ManagerSection from './manager-section.vue';
import TabBadge from './tab-badge.vue';

// A manager's table loads when it first shows, and one in a tab that the user opens at once, wherever the page is
// scrolled: a short tab that replaces a long one at the bottom of the page shortens it, which can leave the tab's panel
// below the fold.
const {
    tabs,
    resource,
    record,
    readOnly = false,
    contentLabel,
} = defineProps<{
    tabs: RelationManagerTab[];
    // The managers' endpoints are under the owner record's URL.
    resource: Resource;
    record: ResourceRecord;
    // As on the View page.
    readOnly?: boolean;
    // Of the `content` slot's tab.
    contentLabel?: string;
}>();
const slots = defineSlots<{
    // The record's own form or infolist, as the first tab.
    content?: () => unknown;
}>();

// The query string key that names the open manager's tab, whose table the server sends with the page.
const RELATION = 'relation';

// The tab of the record's own form or infolist, when the managers' tabs follow it.
const CONTENT = '';

const t = useTranslator();
const page = usePage<{ relationManagerBadges?: Record<string, NavigationBadge> | null }>();
const badges = computed(() => page.props.relationManagerBadges);
const keys = computed(() => [...(slots.content ? [CONTENT] : []), ...tabs.map((tab) => tab.name)]);
const { open, setOpen, landed } = useQueryKey(RELATION, keys);
// Whether the user has opened a tab, whose managers then load at once.
const opened = ref(false);
const row = useTemplateRef('row');
useSelectedTabInView(() => elementOf(row.value), open);
const lone = computed(() => (!slots.content && tabs.length === 1 && !tabs[0].managers?.length ? tabs[0] : undefined));

const sectionOf = (tab: RelationManagerTab) => ({
    tab,
    badge: badges.value?.[tab.name],
    // A reload sent before the tab's URL lands carries the URL it was sent from, which Inertia then puts back.
    wait: open.value !== landed.value,
    resource,
    record,
    readOnly,
});

function choose(value: unknown) {
    if (value === null) return;
    opened.value = true;
    setOpen(value as string);
}
</script>

<template>
    <ManagerSection v-if="lone" :key="lone.name" v-bind="sectionOf(lone)" heading />
    <section v-else :aria-label="t('relation_managers.label')" class="min-w-0">
        <Tabs :value="open" @value-change="choose">
            <!-- The selected tab's bar hangs under it, which the scrolling list keeps room for rather than clip. -->
            <TabsList
                ref="row"
                variant="line"
                data-halogen-tabs=""
                class="max-w-full justify-start overflow-x-auto pb-1.5 group-data-horizontal/tabs:h-auto"
            >
                <TabsTrigger
                    v-if="$slots.content"
                    :value="CONTENT"
                    :data-halogen-tab="CONTENT"
                    :data-halogen-state="open === CONTENT ? 'active' : 'inactive'"
                >
                    {{ contentLabel }}
                </TabsTrigger>
                <TabsTrigger
                    v-for="tab in tabs"
                    :key="tab.name"
                    :value="tab.name"
                    :data-halogen-tab="tab.name"
                    :data-halogen-state="open === tab.name ? 'active' : 'inactive'"
                >
                    <Icon v-if="tab.icon" :name="tab.icon" />{{ tab.label
                    }}<TabBadge v-if="badges?.[tab.name]" :badge="badges[tab.name]" />
                </TabsTrigger>
            </TabsList>
            <TabsContent v-if="$slots.content" :value="CONTENT" class="min-w-0 pt-2">
                <slot name="content" />
            </TabsContent>
            <TabsContent
                v-for="tab in tabs"
                :key="tab.name"
                :value="tab.name"
                class="flex min-w-0 flex-col gap-3 pt-2 sm:gap-5"
            >
                <ManagerSection
                    v-for="member in tab.managers?.length ? tab.managers : [tab]"
                    :key="member.name"
                    v-bind="sectionOf(member)"
                    :heading="!!tab.managers?.length"
                    :eager="opened && open === tab.name"
                />
            </TabsContent>
        </Tabs>
    </section>
</template>
