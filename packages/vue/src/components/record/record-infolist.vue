<script lang="ts">
import { lazyPart } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';

// Only an infolist with translatable entries shows it.
const InfolistLocaleSwitcher = lazyPart(chunks.infolistLocaleSwitcher);
</script>

<script setup lang="ts">
import { recordUrl, type ActionView, type EntryAction, type Infolist, type RecordView } from '@halogenhq/core';
import { computed } from 'vue';
import { useActionRunner } from '@/components/actions/action-runner';
import { RecordActions } from '@/components/actions/record-actions';
import InfolistRenderer from '@/components/infolist-renderer.vue';
import PartSuspense from '@/components/suspense.vue';
import { Skeleton } from '@/components/ui/skeleton';
import { usePanel } from '@/lib/panel-context';

// The entries' suffix actions and the sections' header actions run on the record as its page's header actions do.
const { resource, infolist, record, entryUrls, lazyEntries, fillsPage } = defineProps<
    Pick<RecordView, 'resource' | 'record' | 'entryUrls' | 'lazyEntries'> & {
        infolist: Infolist;
        fillsPage: boolean;
    }
>();
defineSlots<{ after?: () => unknown }>();
defineOptions({ inheritAttrs: false });

const panel = usePanel();
const base = computed(() => `${panel.value.path}/${resource.slug}`);
const runner = useActionRunner(() => ({
    slug: resource.slug,
    resourceUrl: base.value,
    uploads: { resource: resource.slug },
}));
// The page's header already binds the action's keys, which a second binding would take from it.
const recordAction = ({ action, state }: EntryAction, view: ActionView) => ({
    items: [{ ...action, keyBindings: undefined }],
    states: state ? { [action.name]: state } : {},
    resource,
    record,
    recordUrl: recordUrl(base.value, resource, record),
    resourceUrl: base.value,
    runner: { run: runner.run, running: runner.running.value },
    view,
});
</script>

<template>
    <PartSuspense v-if="infolist.locales && fillsPage">
        <InfolistLocaleSwitcher :locales="infolist.locales" />
        <template #fallback><Skeleton aria-hidden="true" class="h-8 w-48" /></template>
    </PartSuspense>
    <InfolistRenderer
        :infolist="infolist"
        :record="record"
        :entry-urls="entryUrls"
        :lazy-entries="lazyEntries"
        :fills-page="fillsPage"
    >
        <template #suffixAction="entry">
            <RecordActions
                v-if="entry.state"
                v-bind="recordAction(entry, entry.action.icon ? 'iconButton' : 'link')"
                inline
            />
        </template>
        <template #headerAction="entry">
            <RecordActions v-if="entry.state" v-bind="recordAction(entry, 'button')" />
        </template>
        <template v-if="$slots.after" #after><slot name="after" /></template>
    </InfolistRenderer>
    <component :is="runner.modal" />
</template>
