<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// Only a form with translatable fields shows it.
const LocaleSwitcher = lazyPart(() => import('@/components/form/locale-switcher.vue'));
</script>

<script setup lang="ts">
import type { FormContext } from '@/components/form/form-field';
import PartSuspense from '@/components/suspense.vue';
import { Skeleton } from '@/components/ui/skeleton';
import { useFormSelector } from '@/lib/use-form-store';
import FormFields from './form-fields.vue';

const { context } = defineProps<{
    context: FormContext;
    fillsPage?: boolean;
    autofocus?: string;
    row?: boolean;
}>();
const { store } = context;
const translates = useFormSelector(store, (form) => form.locales !== undefined);
</script>

<template>
    <!-- The translatable fields show one content locale at a time, which the switcher above them picks. -->
    <div v-if="translates" class="flex flex-col gap-3 sm:gap-5">
        <PartSuspense>
            <LocaleSwitcher :store="store" :in-address="fillsPage" />
            <template #fallback><Skeleton class="h-8 w-48" /></template>
        </PartSuspense>
        <FormFields :context="context" :fills-page="fillsPage" :autofocus="autofocus" :row="row" />
    </div>
    <FormFields v-else :context="context" :fills-page="fillsPage" :autofocus="autofocus" :row="row" />
</template>
