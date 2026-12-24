<script lang="ts">
import type { MessageKey, Status } from '@halogenhq/core';
import { CircleAlertIcon, CircleCheckIcon, CircleXIcon, InfoIcon } from '@lucide/vue';

const statusIcons: Record<Status, typeof InfoIcon> = {
    success: CircleCheckIcon,
    warning: CircleAlertIcon,
    danger: CircleXIcon,
    info: InfoIcon,
};

// What screen readers hear before the heading.
const statusLabels: Record<Status, MessageKey> = {
    success: 'forms.callout.statuses.success',
    warning: 'forms.callout.statuses.warning',
    danger: 'forms.callout.statuses.danger',
    info: 'forms.callout.statuses.info',
};
</script>

<script setup lang="ts">
import { colorClass, type Callout } from '@halogenhq/core';
import { ActionsRow } from '@/components/fields/form-actions';
import Icon from '@/components/icon.vue';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// A note, not an alert, so that showing it as the user edits the form doesn't interrupt them.
defineProps<{ component: Callout }>();
const t = useTranslator();
</script>

<template>
    <!-- The control actions' small buttons (h-7) sit over the heading's row, so the callout keeps their height between
    its insets (py-2) when the heading alone would be shorter. -->
    <Alert
        role="note"
        :class="
            cn(
                colorClass(component.color ?? component.status ?? 'gray', 'surface'),
                !!component.controlActions?.length && 'min-h-11',
            )
        "
    >
        <Icon v-if="component.icon" :name="component.icon" aria-hidden="true" />
        <component :is="statusIcons[component.status]" v-else-if="component.status" aria-hidden="true" />
        <AlertTitle role="heading" :aria-level="3">
            <span v-if="component.status" class="sr-only">{{ t(statusLabels[component.status]) }}{{ ' ' }}</span>
            {{ component.heading }}
        </AlertTitle>
        <!-- The muted gray loses 4.5:1 against a tinted background. -->
        <AlertDescription v-if="component.description" class="text-foreground/80">
            {{ component.description }}
        </AlertDescription>
        <div v-if="component.controlActions?.length" data-slot="alert-action" class="absolute end-2 top-2">
            <ActionsRow :actions="component.controlActions" />
        </div>
        <ActionsRow
            v-if="component.footerActions?.length"
            :actions="component.footerActions"
            class="mt-2 group-has-[>svg]/alert:col-start-2"
        />
    </Alert>
</template>
