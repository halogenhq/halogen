<script lang="ts">
import { lazyPart } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';

const RecordNeighbours = lazyPart(chunks.recordNeighbours);
</script>

<script setup lang="ts">
import { listOf, type RecordNavigation, type Resource } from '@halogenhq/core';
import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import PartSuspense from '@/components/suspense.vue';
import { Skeleton } from '@/components/ui/skeleton';
import WhenShown from '@/components/when-shown.vue';

// The records before and after the page's in the list that the user came from, on the same page of theirs, and the
// record's place in it. A page that was opened from elsewhere has none. It ends the header's actions, where the links
// stay under the pointer from one record to the next, whose actions may differ.
const { resource, page: name } = defineProps<{ resource: Resource; page: 'view' | 'edit' }>();
const page = usePage<{ recordNavigation?: RecordNavigation | null }>();
const list = computed(() => (resource.withoutRecordNavigation ? undefined : listOf(page.url)));
const placeholder = 'h-8 w-22 @lg:w-36';
</script>

<template>
    <!-- Without neighbours it would still take the gap between the header's actions. -->
    <div v-if="list !== undefined" class="ms-auto shrink-0 empty:hidden">
        <WhenShown prop="recordNavigation" eager>
            <PartSuspense v-if="page.props.recordNavigation">
                <RecordNeighbours
                    :neighbours="page.props.recordNavigation"
                    :resource="resource"
                    :page="name"
                    :list="list"
                />
                <template #fallback><Skeleton aria-hidden="true" :class="placeholder" /></template>
            </PartSuspense>
            <template #fallback><Skeleton aria-hidden="true" :class="placeholder" /></template>
        </WhenShown>
    </div>
</template>
