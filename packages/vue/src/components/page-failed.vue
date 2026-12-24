<script setup lang="ts">
import { CircleAlertIcon } from '@lucide/vue';
import { Button } from '@/components/patterns/button';
import EmptyState from '@/components/patterns/empty-state.vue';
import { useTranslator } from '@/lib/i18n';

// In the place of a page's content that threw as it drew. The panel around it goes on.
const emit = defineEmits<{ retry: [] }>();
const t = useTranslator();
const reload = () => window.location.reload();
</script>

<template>
    <div role="alert">
        <EmptyState :title="t('errors.page_failed')" :description="t('errors.descriptions.page_failed')">
            <template #icon><CircleAlertIcon /></template>
            <template #actions>
                <Button variant="outline" @click="reload">{{ t('errors.actions.reload') }}</Button>
                <Button @click="emit('retry')">{{ t('errors.actions.retry') }}</Button>
            </template>
        </EmptyState>
    </div>
</template>
