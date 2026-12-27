<script lang="ts">
import type { MessageKey, SaveFailure } from '@halogenhq/core';

const FAILURES: Record<SaveFailure, MessageKey> = {
    offline: 'resources.form.offline',
    unreachable: 'resources.form.unreachable',
    refused: 'resources.form.not_saved',
};
</script>

<script setup lang="ts">
import { CircleAlertIcon, CircleCheckIcon } from '@lucide/vue';
import { Button } from '@/components/patterns/button';
import Spinner from '@/components/patterns/spinner.vue';
import { useTranslator } from '@/lib/i18n';

// The form's status, at the end of its actions, or over them on a phone: the first that holds, and with the errors that
// the changes aren't saved. A screen reader hears it as it changes, and a failed save at once.
defineProps<{
    saving: boolean;
    failure: SaveFailure | null;
    // How many fields have an error.
    errors: number;
    isDirty: boolean;
    saved: boolean;
    // The count of the errors is a button that `nextError` answers, which focuses the next field with one.
    findsErrors?: boolean;
}>();
const emit = defineEmits<{ retry: []; nextError: [] }>();
const t = useTranslator();
</script>

<template>
    <!-- Without a status it takes no line of a phone's bar, and its live region stays. -->
    <div
        data-form-status=""
        class="ms-auto flex items-center gap-2 text-sm text-muted-foreground max-sm:order-first max-sm:basis-full max-sm:has-[>[role=status]:only-child:empty]:absolute [&_svg]:size-4 [&_svg]:shrink-0"
    >
        <div
            role="status"
            class="flex items-center gap-1.5 not-has-[>svg]:gap-3 max-sm:grow max-sm:not-has-[>svg]:justify-between"
        >
            <template v-if="saving"><Spinner />{{ t('resources.form.saving') }}</template>
            <template v-else-if="failure" />
            <template v-else-if="errors > 0">
                <Button
                    v-if="findsErrors"
                    type="button"
                    variant="ghost"
                    size="sm"
                    class="text-destructive hover:text-destructive max-sm:-ms-2.75"
                    @click="emit('nextError')"
                >
                    <CircleAlertIcon aria-hidden="true" />{{ t('forms.layouts.errors', { count: errors }) }}
                </Button>
                <span v-else class="flex items-center gap-1.5 text-destructive">
                    <CircleAlertIcon aria-hidden="true" />{{ t('forms.layouts.errors', { count: errors }) }}
                </span>
                <span v-if="isDirty">{{ t('resources.form.dirty') }}</span>
            </template>
            <template v-else-if="isDirty">{{ t('resources.form.dirty') }}</template>
            <template v-else-if="saved">
                <CircleCheckIcon aria-hidden="true" class="text-success-text" />{{ t('resources.form.autosaved') }}
            </template>
        </div>
        <div v-if="!saving && failure" role="alert" class="flex items-center gap-2 text-destructive">
            <span class="flex items-center gap-1.5">
                <CircleAlertIcon aria-hidden="true" />{{ t(FAILURES[failure]) }}
            </span>
            <Button type="button" variant="outline" size="sm" class="text-foreground" @click="emit('retry')">
                {{ t('network.retry') }}
            </Button>
        </div>
    </div>
</template>
