<script setup lang="ts">
import { Skeleton } from '@/components/ui/skeleton';
import { useTranslator } from '@/lib/i18n';

const t = useTranslator();
</script>

<template>
    <div role="status" :aria-label="t('peek.loading')" class="flex flex-col gap-2">
        <Skeleton class="h-4 w-1/4" />
        <Skeleton class="h-4 w-3/4" />
        <Skeleton class="h-4 w-1/2" />
    </div>
</template>
