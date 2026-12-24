<script lang="ts">
import { lazyPart } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';

const RelationManagers = lazyPart(chunks.relationManagers);
</script>

<script setup lang="ts">
import type { RelationManagerTab, Resource, ResourceRecord } from '@halogenhq/core';
import TableSkeleton from '@/components/relation-managers/manager-skeleton.vue';
import { RenderHook } from '@/components/render-hook';
import PartSuspense from '@/components/suspense.vue';
import { useTranslator } from '@/lib/i18n';

// The View page's managers, after the `content` slot's tab, the record's own, when the resource combines them.
defineProps<{ tabs: RelationManagerTab[]; resource: Resource; record: ResourceRecord }>();
defineSlots<{ content?: () => unknown }>();
const t = useTranslator();
</script>

<template>
    <template v-if="tabs.length > 0">
        <RenderHook hook="relationManagerBefore" />
        <!-- Until the tabs' code arrives, a combined page shows its own tab alone, and another the first relation's
            table loading in its place. -->
        <PartSuspense>
            <RelationManagers
                :tabs="tabs"
                :resource="resource"
                :record="record"
                read-only
                :content-label="t('actions.view')"
            >
                <template v-if="$slots.content" #content><slot name="content" /></template>
            </RelationManagers>
            <template #fallback>
                <slot name="content"><TableSkeleton :label="tabs[0]!.label" /></slot>
            </template>
        </PartSuspense>
        <RenderHook hook="relationManagerAfter" />
    </template>
</template>
