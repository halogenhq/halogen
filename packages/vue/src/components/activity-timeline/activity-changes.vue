<script lang="ts">
import type { ActivityChange } from '@halogenhq/core';
</script>

<script setup lang="ts">
import { RotateCcwIcon } from '@lucide/vue';
import type { HTMLAttributes } from 'vue';
import { Button } from '@/components/patterns/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import ChangeDetail from './change-detail.vue';

// Each value is formatted as the record's View page formats the field. One that the model keeps secret reads "changed".
const {
    changes,
    canRestore = false,
    class: className,
} = defineProps<{
    changes: ActivityChange[];
    // The timeline offers to restore each change that the viewer may restore.
    canRestore?: boolean;
    class?: HTMLAttributes['class'];
}>();
const emit = defineEmits<{ restore: [field: string] }>();
const t = useTranslator();
</script>

<template>
    <dl v-if="changes.length > 0" :class="cn('grid gap-2 text-sm', className)">
        <!-- The gap keeps a value clear of the restore button above it, as WCAG 2.5.8 asks of a small target. -->
        <div v-for="change in changes" :key="change.field" :class="cn('min-w-0', canRestore && 'grid gap-1')">
            <dt class="flex items-center gap-1 text-xs font-medium text-muted-foreground">
                {{ change.label }}
                <Button
                    v-if="canRestore && change.restorable"
                    variant="ghost"
                    size="icon-xs"
                    :aria-label="t('activity.restore.field', { label: change.label })"
                    :title="t('activity.restore.field', { label: change.label })"
                    @click="emit('restore', change.field)"
                >
                    <RotateCcwIcon aria-hidden="true" />
                </Button>
            </dt>
            <dd class="min-w-0">
                <ChangeDetail :change="change" />
            </dd>
        </div>
    </dl>
</template>
