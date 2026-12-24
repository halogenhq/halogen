<script setup lang="ts">
import type { Paginator } from '@halogenhq/core';
import { pageTurn, type PageChange } from '@halogenhq/core/table';
import { computed } from 'vue';
import { Button } from '@/components/patterns/button';
import { PaginationEllipsis, PaginationItem } from '@/components/ui/pagination';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

const { records } = defineProps<{ records: Paginator }>();
const emit = defineEmits<{ turn: [changes: PageChange] }>();
const t = useTranslator();
// The first and last links are the previous and next pages, which have their own buttons.
const links = computed(() => records.links.slice(1, -1));
</script>

<template>
    <PaginationItem v-for="(link, index) in links" :key="link.page ?? `gap-${index}`" class="hidden @5xl:block">
        <Button
            v-if="link.page"
            :variant="link.active ? 'outline' : 'ghost'"
            :class="cn('min-w-8', !link.active && 'text-muted-foreground')"
            :aria-label="t('table.pagination.go_to_page', { page: link.page })"
            :aria-current="link.active ? 'page' : undefined"
            @click="!link.active && emit('turn', pageTurn(records, link.page))"
        >
            {{ link.page }}
        </Button>
        <PaginationEllipsis v-else />
    </PaginationItem>
</template>
