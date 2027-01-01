<script setup lang="ts">
import type { RowTarget } from '@halogenhq/core/table';
import { config, Link } from '@inertiajs/vue3';
import { computed } from 'vue';
import { useIsPanelUrl } from '@/lib/use-is-panel-url';
import { useNavigation } from '@/lib/use-row-navigation';

// Out of the tab order where the row takes the focus. A panel link prefetches on mousedown, which a pointer sweeping
// across the rows never starts; any other may lead to a page that isn't Inertia's, so it is a plain link.
const { target, focusable } = defineProps<{ target: RowTarget; focusable: boolean }>();
const isPanelUrl = useIsPanelUrl();
useNavigation('links');
const link = computed(() => ({ tabindex: focusable ? undefined : -1, 'data-row-link': '' }));
</script>

<template>
    <a v-if="!isPanelUrl(target.url)" :href="target.url" v-bind="link"><slot /></a>
    <Link v-else-if="target.only" :href="target.url" :only="target.only" preserve-state preserve-scroll v-bind="link"
        ><slot
    /></Link>
    <!-- A click prefetch expires immediately by default. A second press would fetch the same edit page again and could
         replace the form just as its user saves it. Keep it until the usual expiry or a tagged write. -->
    <Link
        v-else
        :href="target.url"
        prefetch="click"
        :cache-for="config.get('prefetch.cacheFor')"
        :cache-tags="target.cacheTags"
        v-bind="link"
        ><slot
    /></Link>
</template>
