<script lang="ts">
// The count from which the user is told to make new ones.
const LOW_RECOVERY_CODES = 3;
</script>

<script setup lang="ts">
import { TriangleAlertIcon } from '@lucide/vue';
import { computed } from 'vue';
import { useTranslator } from '@/lib/i18n';

const { count, canRegenerate } = defineProps<{ count: number; canRegenerate: boolean }>();
const t = useTranslator();
const remaining = computed(() => t('auth.multi_factor.recovery_codes.remaining', { count }));
const warning = computed(() =>
    canRegenerate ? `${remaining.value}. ${t('auth.multi_factor.recovery_codes.running_low')}` : `${remaining.value}.`,
);
</script>

<template>
    <p v-if="count > LOW_RECOVERY_CODES" class="text-sm text-muted-foreground">{{ remaining }}</p>
    <p v-else class="flex items-start gap-1.5 text-sm text-warning-text">
        <TriangleAlertIcon aria-hidden="true" class="mt-0.5 size-4 shrink-0" />
        <span>{{ warning }}</span>
    </p>
</template>
