<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { SECONDARY } from './secondary';

defineProps<{ href: string }>();
</script>

<template>
    <Link :href="href" :class="SECONDARY"><slot /></Link>
</template>
