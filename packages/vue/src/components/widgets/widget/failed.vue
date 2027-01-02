<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { Button } from '@/components/patterns/button';
import { Alert, AlertAction, AlertDescription } from '@/components/ui/alert';
import { useTranslator } from '@/lib/i18n';

// A table's card has no heading but the table's own, which didn't come. `error` comes in debug mode alone.
defineProps<{ prop: string; heading?: string | null; error?: string }>();
const t = useTranslator();
</script>

<template>
    <div class="flex flex-col gap-4">
        <h2 v-if="heading" class="text-sm font-medium">{{ heading }}</h2>
        <Alert>
            <AlertDescription>
                {{ t('widgets.failed') }}
                <code v-if="error" class="mt-1 block font-mono text-xs wrap-anywhere whitespace-pre-wrap">{{
                    error
                }}</code>
            </AlertDescription>
            <AlertAction>
                <Button variant="outline" size="xs" @click="router.reload({ only: [prop] })">
                    {{ t('widgets.retry') }}
                </Button>
            </AlertAction>
        </Alert>
    </div>
</template>
