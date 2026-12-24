<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { SECONDARY } from './secondary';
</script>

<template>
    <Link :class="SECONDARY"><slot /></Link>
</template>
