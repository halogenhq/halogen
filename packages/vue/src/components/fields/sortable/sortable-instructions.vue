<script setup lang="ts">
import { useTranslator } from '@/lib/i18n';

const t = useTranslator();
</script>

<template>
    <!-- Every handle of a list points to them by its id, for screen readers alone. -->
    <span hidden>{{ t('forms.fields.sortable.instructions') }}</span>
</template>
