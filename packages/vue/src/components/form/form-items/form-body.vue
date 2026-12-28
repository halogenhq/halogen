<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// Only a form with translatable fields shows it.
const LocaleSwitcher = lazyPart(() => import('@/components/form/locale-switcher.vue'));
</script>

<script setup lang="ts">
import type { FormContext } from '@/components/form/form-field';
import { CARD_COLUMN, useInCard } from '@/components/patterns/section';
import PartSuspense from '@/components/suspense.vue';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';
import { useFormSelector } from '@/lib/use-form-store';
import FormFields from './form-fields.vue';

const { context } = defineProps<{
    context: FormContext;
    fillsPage?: boolean;
    autofocus?: string;
    row?: boolean;
}>();
const { store } = context;
const inCard = useInCard();
const translates = useFormSelector(store, (form) => form.locales !== undefined);
</script>

<template>
    <!-- The translatable fields show one content locale, or two side by side, which the switcher above them picks. -->
    <div v-if="translates" class="flex flex-col gap-3 sm:gap-5">
        <div :class="cn('empty:hidden', inCard === 'beside' && CARD_COLUMN)">
            <PartSuspense>
                <LocaleSwitcher :store="store" :in-address="fillsPage" />
                <template #fallback><Skeleton class="h-7 w-48" /></template>
            </PartSuspense>
        </div>
        <FormFields :context="context" :fills-page="fillsPage" :autofocus="autofocus" :row="row" />
    </div>
    <FormFields v-else :context="context" :fills-page="fillsPage" :autofocus="autofocus" :row="row" />
</template>
