<script lang="ts">
import type { ActivityChange } from '@halogenhq/core';

// In characters. A longer value shows behind a toggle.
const LONG_TEXT = 120;

function isLong(change: ActivityChange): boolean {
    switch (change.component?.component) {
        case 'Textarea':
        case 'RichEditor':
        case 'MarkdownEditor':
        case 'CodeEditor':
        case 'KeyValue':
            return true;
        default:
            return [change.old, change.new].some((value) => typeof value === 'string' && value.length > LONG_TEXT);
    }
}
</script>

<script setup lang="ts">
import { ArrowRightIcon, RotateCcwIcon } from '@lucide/vue';
import type { HTMLAttributes } from 'vue';
import { Button } from '@/components/patterns/button';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import ChangedValue from './changed-value.vue';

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
                <span v-if="change.masked" class="text-muted-foreground italic">{{ t('activity.changed') }}</span>
                <Collapsible v-else-if="isLong(change)">
                    <CollapsibleTrigger>
                        <template #render="{ props, children }">
                            <Button variant="link" size="sm" class="h-auto p-0" v-bind="props">
                                <component :is="children" />
                            </Button>
                        </template>
                        {{ t('activity.show_change') }}
                    </CollapsibleTrigger>
                    <CollapsibleContent class="mt-1 grid gap-1">
                        <ChangedValue :change="change" is-old />
                        <ChangedValue :change="change" />
                    </CollapsibleContent>
                </Collapsible>
                <span v-else class="flex flex-wrap items-center gap-x-2 gap-y-1">
                    <ChangedValue :change="change" is-old />
                    <ArrowRightIcon aria-hidden="true" class="size-3.5 text-muted-foreground rtl:rotate-180" />
                    <ChangedValue :change="change" />
                </span>
            </dd>
        </div>
    </dl>
</template>
