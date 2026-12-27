<script setup lang="ts">
import type { DiscussionMessage } from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import { computed } from 'vue';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

// What a user's message and an answer of the assistant have in common.
const { label, message } = defineProps<{ label: string; message: DiscussionMessage }>();
defineSlots<{ avatar: () => unknown; heading: () => unknown; default: () => unknown }>();

const t = useTranslator();
const locale = useFormattingLocale();
const timeZone = useTimeZone();
const date = computed(() =>
    formatDate(message.createdAt, { format: 'since', locale: locale.value, timeZone: timeZone.value }),
);
</script>

<template>
    <article
        :data-message="message.id"
        tabindex="-1"
        class="flex scroll-m-4 gap-3 rounded-md outline-offset-4"
        :aria-label="label"
    >
        <slot name="avatar" />
        <div class="min-w-0 flex-1">
            <p class="flex flex-wrap items-baseline gap-x-2 text-sm">
                <span><slot name="heading" /></span>
                <time
                    v-if="date"
                    :datetime="date.machine"
                    :title="date.full"
                    class="text-xs text-muted-foreground"
                    data-allow-mismatch
                    >{{ date.text }}</time
                >
                <span v-if="message.editedAt && !message.deleted" class="text-xs text-muted-foreground"
                    >({{ t('discussions.edited') }})</span
                >
            </p>
            <slot />
        </div>
    </article>
</template>
