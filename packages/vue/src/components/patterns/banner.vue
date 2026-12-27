<script lang="ts">
import type { Color } from '@halogenhq/core';
import { CircleAlertIcon, CircleCheckIcon, InfoIcon, TriangleAlertIcon } from '@lucide/vue';

export type BannerTone = 'info' | 'success' | 'warning' | 'danger';

const TONES: Record<BannerTone, { color: Color; icon: typeof InfoIcon }> = {
    info: { color: 'info', icon: InfoIcon },
    success: { color: 'success', icon: CircleCheckIcon },
    warning: { color: 'warning', icon: TriangleAlertIcon },
    danger: { color: 'danger', icon: CircleAlertIcon },
};
</script>

<script setup lang="ts">
import { colorClass } from '@halogenhq/core';
import type { HTMLAttributes } from 'vue';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { cn } from '@/lib/cn';

// A message across its region in its tone's surface, with its icon, title and text, and its actions at the end. A
// warning or a danger banner is an alert, which a screen reader reads as it appears; the others are a status.
const {
    tone = 'info',
    title,
    class: className,
} = defineProps<{ tone?: BannerTone; title?: string; class?: HTMLAttributes['class'] }>();
defineSlots<{ default?: () => unknown; title?: () => unknown; actions?: () => unknown }>();
</script>

<template>
    <Alert
        :role="tone === 'warning' || tone === 'danger' ? 'alert' : 'status'"
        :data-tone="tone"
        :class="cn(colorClass(TONES[tone].color, 'surface'), className)"
    >
        <div class="flex min-w-0 flex-wrap items-center gap-x-4 gap-y-2">
            <!-- The icon stands by the text's first line, however tall the actions make the row. -->
            <div class="flex min-w-0 grow basis-64 gap-2">
                <component :is="TONES[tone].icon" aria-hidden="true" class="mt-0.5 size-4 shrink-0" />
                <div class="min-w-0 flex-1">
                    <AlertTitle v-if="title || $slots.title">
                        <slot name="title">{{ title }}</slot>
                    </AlertTitle>
                    <!-- The muted gray loses 4.5:1 against a tinted background. -->
                    <AlertDescription v-if="$slots.default" class="text-current"><slot /></AlertDescription>
                </div>
            </div>
            <div v-if="$slots.actions" class="ms-auto flex flex-wrap gap-2"><slot name="actions" /></div>
        </div>
    </Alert>
</template>
