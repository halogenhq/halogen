<script setup lang="ts">
import EmptyState from '@/components/patterns/empty-state.vue';
import { useTranslator } from '@/lib/i18n';

const t = useTranslator();
</script>

<template>
    <!-- Where the user has removed every widget. -->
    <EmptyState
        :title="t('widgets.layout.empty')"
        :description="t('widgets.layout.empty_description')"
        class="rounded-xl border border-dashed"
    />
</template>
