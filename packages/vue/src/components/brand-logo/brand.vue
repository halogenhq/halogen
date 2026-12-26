<script setup lang="ts">
import type { Panel } from '@halogenhq/core';
import BrandLogo from './brand-logo.vue';
import BrandMonogram from './brand-monogram.vue';

// The panel's logo, or its monogram and name, above a page that has no sidebar.
const { panel } = defineProps<{ panel: Panel }>();
</script>

<template>
    <BrandLogo v-if="panel.brandLogo" :panel="panel" class="min-w-0 object-contain object-left rtl:object-right" />
    <div v-else class="flex min-w-0 items-center gap-2.5 text-sm font-semibold wrap-anywhere">
        <BrandMonogram :panel="panel" />
        {{ panel.brandName }}
    </div>
</template>
