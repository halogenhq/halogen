<script setup lang="ts">
import { pageAddress } from '@halogenhq/core';
import { isOtherOrigin } from '@halogenhq/core/tenant-menu';
import { Link } from '@inertiajs/vue3';

// Another origin, such as another tenant's domain, loads in full.
const { href } = defineProps<{ href: string }>();
</script>

<template>
    <a v-if="isOtherOrigin(href, pageAddress())" :href="href"><slot /></a>
    <Link v-else :href="href"><slot /></Link>
</template>
