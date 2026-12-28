<script setup lang="ts">
import { FilterIcon } from '@lucide/vue';
import type { HTMLAttributes } from 'vue';
import AliasedIcon from '@/components/aliased-icon.vue';
import { Button } from '@/components/patterns/button';
import { Badge } from '@/components/ui/badge';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// The button that opens a list's or a dashboard's filters, with the count of the active ones.
const { count, class: className } = defineProps<{ count: number; class?: HTMLAttributes['class'] }>();
const t = useTranslator();
</script>

<template>
    <Button
        variant="outline"
        :class="
            cn(
                count === 0 &&
                    '@max-sm/list:w-8 @max-sm/list:px-0 max-sm:in-data-[slot=page-actions]:aspect-square max-sm:in-data-[slot=page-actions]:px-0',
                className,
            )
        "
    >
        <AliasedIcon alias="tablesFiltersTriggerButton" :fallback="FilterIcon" aria-hidden="true" />
        <!-- A phone keeps the funnel and the count, whose room the list's search or the page's title takes. -->
        <span class="@max-sm/list:sr-only max-sm:in-data-[slot=page-actions]:sr-only">{{
            t('table.filters.label')
        }}</span>
        <!-- Named "Filters 2", its label and its count as they show (WCAG 2.5.3); the flex layout drops the space. -->
        <template v-if="count > 0">{{ ' ' }}<Badge variant="secondary">{{ count }}</Badge></template>
    </Button>
</template>
