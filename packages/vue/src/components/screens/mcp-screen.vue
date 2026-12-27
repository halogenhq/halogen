<script lang="ts">
// How many records the screen's one table counts.
function totalOf(data: McpScreen['data']): number | undefined {
    const [part, ...others] = Object.values(data);
    if (part?.type !== 'table' || others.length > 0) return undefined;
    return 'total' in part.table.records ? part.table.records.total : undefined;
}
</script>

<script setup lang="ts">
import type { McpScreen } from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import { computed } from 'vue';
import { Button } from '@/components/patterns/button';
import ScreenView from '@/components/screens/screen-view.vue';
import {
    Card,
    CardAction,
    CardContent,
    CardDescription,
    CardFooter,
    CardHeader,
    CardTitle,
} from '@/components/ui/card';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

// A screen in an AI client, whose frame is the card's edge. One of another build shows its title and the way to the
// panel.
const { answer, isStale } = defineProps<{ answer: McpScreen; isStale: boolean }>();

const t = useTranslator();
const locale = useFormattingLocale();
const timeZone = useTimeZone();
const total = computed(() => (isStale ? undefined : totalOf(answer.data)));
// The client keeps an old card in its chat, which says when it was true.
const readAt = computed(() =>
    formatDate(answer.readAt, { format: 'dateTime', locale: locale.value, timeZone: timeZone.value }),
);
</script>

<template>
    <main :aria-label="answer.screen.title">
        <Card size="sm" class="gap-0 rounded-none py-0 ring-0">
            <CardHeader class="px-4 py-2.5">
                <CardTitle>
                    <h4>{{ answer.screen.title }}</h4>
                </CardTitle>
                <CardAction v-if="total !== undefined" class="text-sm text-muted-foreground tabular-nums">{{
                    total
                }}</CardAction>
                <CardDescription v-if="answer.screen.description">{{ answer.screen.description }}</CardDescription>
            </CardHeader>
            <CardContent v-if="!isStale" class="min-w-0 px-0">
                <ScreenView :view="answer.screen" place="answer" />
            </CardContent>
            <CardFooter class="justify-between gap-3 rounded-none bg-transparent px-4 py-2.5">
                <time v-if="readAt" :datetime="readAt.machine" class="min-w-0 text-xs text-muted-foreground">
                    {{ t('screens.read_at', { time: readAt.text }) }}
                </time>
                <Button variant="outline" size="sm">
                    <template #render="{ props, children }">
                        <a v-bind="props" :href="answer.screen.url ?? answer.panel.url"><component :is="children" /></a>
                    </template>
                    {{ t('screens.open_in_panel') }}
                </Button>
            </CardFooter>
        </Card>
    </main>
</template>
