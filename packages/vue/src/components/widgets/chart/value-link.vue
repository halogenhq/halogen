<script setup lang="ts">
import { Link } from '@inertiajs/vue3';

// A value that leads to the list of the records behind it.
defineProps<{ url: string | null | undefined }>();
</script>

<template>
    <Link
        v-if="url"
        :href="url"
        class="relative hit-area rounded-sm underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
    >
        <slot />
    </Link>
    <slot v-else />
</template>
