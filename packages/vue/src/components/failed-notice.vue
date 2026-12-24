<script setup lang="ts">
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';

defineEmits<{ retry: [] }>();
const t = useTranslator();
</script>

<template>
    <div
        role="alert"
        class="flex min-w-0 flex-wrap items-center gap-x-3 gap-y-2 rounded-lg border p-3 text-start text-sm text-muted-foreground"
    >
        <div class="min-w-0 wrap-anywhere"><slot /></div>
        <Button type="button" variant="outline" size="sm" @click="$emit('retry')">{{
            t('errors.actions.retry')
        }}</Button>
    </div>
</template>
