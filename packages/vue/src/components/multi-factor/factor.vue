<script setup lang="ts">
import StatusBadge from '@/components/patterns/status-badge.vue';
import { useTranslator } from '@/lib/i18n';

// The icon stays beside the name at every width, and the buttons go under the text in a narrow card. The `rows` go
// under both, as wide as the row.
const {
    title,
    description,
    isEnabled = undefined,
} = defineProps<{ title: string; description?: string; isEnabled?: boolean }>();
defineSlots<{ default?: () => unknown; icon?: () => unknown; details?: () => unknown; rows?: () => unknown }>();
const t = useTranslator();
</script>

<template>
    <div class="flex items-start gap-3 px-(--card-spacing) py-4 first:pt-0 last:pb-0">
        <span class="mt-0.5 text-muted-foreground" aria-hidden="true"><slot name="icon" /></span>
        <div class="flex min-w-0 flex-1 flex-col gap-3">
            <div class="flex flex-col gap-3 @lg:flex-row @lg:items-start">
                <div class="flex min-w-0 flex-1 flex-col gap-1">
                    <div class="flex flex-wrap items-center gap-x-2 gap-y-1">
                        <span class="text-sm font-medium">{{ title }}</span>
                        <StatusBadge v-if="isEnabled !== undefined" :color="isEnabled ? 'success' : 'gray'">
                            {{ t(isEnabled ? 'auth.multi_factor.on' : 'auth.multi_factor.off') }}
                        </StatusBadge>
                    </div>
                    <p v-if="description" class="text-sm text-muted-foreground">{{ description }}</p>
                    <slot name="details" />
                </div>
                <div class="flex flex-wrap gap-2"><slot /></div>
            </div>
            <slot name="rows" />
        </div>
    </div>
</template>
