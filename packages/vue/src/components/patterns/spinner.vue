<script setup lang="ts">
import { Spinner as RegistrySpinner } from '@/components/ui/spinner';
</script>

<template>
    <!-- What waits says so in its own words, in the panel's language, so the registry's status and its English name go. -->
    <RegistrySpinner :role="undefined" :aria-label="undefined" aria-hidden="true" />
</template>
