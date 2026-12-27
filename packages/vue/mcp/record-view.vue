<script setup lang="ts">
import type { RecordView as View } from '@halogenhq/core';
import InfolistRenderer from '@/components/infolist-renderer.vue';

// Takes the place of the panel's in the card, whose records always come with an infolist, so that no form control comes
// with it.
const { resource, record, entryUrls } = defineProps<View>();
defineOptions({ inheritAttrs: false });
</script>

<template>
    <InfolistRenderer v-if="resource.infolist" :infolist="resource.infolist" :record="record" :entry-urls="entryUrls" />
</template>
