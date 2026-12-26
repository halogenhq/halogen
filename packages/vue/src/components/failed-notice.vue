<script setup lang="ts">
import { describeUpdate } from '@halogenhq/core';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';
import { useIsPanelUpdated } from '@/lib/panel-update';

// A part of a panel that the server has updated since the page loaded comes with a reload alone.
defineEmits<{ retry: [] }>();
const t = useTranslator();
const isUpdated = useIsPanelUpdated();
const reload = () => window.location.reload();
</script>

<template>
    <div
        role="alert"
        class="flex min-w-0 flex-wrap items-center gap-x-3 gap-y-2 rounded-lg border p-3 text-start text-sm text-muted-foreground"
    >
        <div class="min-w-0 wrap-anywhere">
            <template v-if="isUpdated">
                <p>{{ t('errors.updated') }}</p>
                <p>{{ describeUpdate(t) }}</p>
            </template>
            <slot v-else />
        </div>
        <Button v-if="isUpdated" type="button" variant="outline" size="sm" @click="reload">{{
            t('errors.actions.reload')
        }}</Button>
        <Button v-else type="button" variant="outline" size="sm" @click="$emit('retry')">{{
            t('errors.actions.retry')
        }}</Button>
    </div>
</template>
