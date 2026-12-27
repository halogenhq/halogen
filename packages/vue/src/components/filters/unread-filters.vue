<script setup lang="ts">
import type { Filter, FilterValue } from '@halogenhq/core';
import { unreadFilters } from '@halogenhq/core/filters';
import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

// A link's filters that the server couldn't read, which the list would leave out in silence.
const props = defineProps<{
    filters: Filter[];
    kept: Record<string, FilterValue>;
    namespace?: string;
}>();

const t = useTranslator();
const locale = useFormattingLocale();
const page = usePage();
const notice = computed(() => unreadFilters(props, page.url, t, locale.value));
</script>

<template>
    <p v-if="notice" role="status" class="text-sm text-muted-foreground">{{ notice }}</p>
</template>
