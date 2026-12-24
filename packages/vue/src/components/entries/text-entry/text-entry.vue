<script setup lang="ts">
import { colorClass, splitList, type TextEntry } from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import { computed, ref } from 'vue';
import TextValues from './text-values.vue';
import { forValue } from '@/components/columns/color';
import { isBlank } from '@/components/columns/placeholder';
import Icon from '@/components/icon.vue';
import { Button } from '@/components/patterns/button';
import { SharedTips } from '@/components/patterns/tip';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { cn } from '@/lib/cn';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

// Formats a value as a text column does (`TextColumnCell`), in the page's foreground. A timestamp without a `format`
// shows as a date and a time.
const { component, value, linked = false } = defineProps<{ component: TextEntry; value: unknown; linked?: boolean }>();

const t = useTranslator();
const timeZone = useTimeZone();
const locale = useFormattingLocale();
const expanded = ref(false);

const items = computed(() => {
    const all =
        typeof value === 'string' && component.separator
            ? splitList(value, component.separator)
            : Array.isArray(value)
              ? value
              : [value];
    return all.filter((item) => !isBlank(item));
});
const limited = computed(() =>
    component.limitList && !expanded.value ? items.value.slice(0, component.limitList) : items.value,
);
const hidden = computed(() => (component.limitList ? items.value.length - component.limitList : 0));
const more = computed(() =>
    hidden.value > 0 && !component.expandableLimitedList ? t('table.list.more', { count: hidden.value }) : undefined,
);
const iconOf = (item: unknown) => forValue(component.icons, item)?.icon;
const values = computed(() => ({ component, items: limited.value, more: more.value, linked, iconOf }));

const dateTooltip = computed(() => {
    const moment = items.value[0];
    if (component.tooltip || !component.dateTooltip || typeof moment !== 'string') return undefined;
    return formatDate(moment, {
        format: component.dateTooltip,
        locale: locale.value,
        timeZone: component.timezone ?? timeZone.value,
        dateStyle: component.dateStyle ?? undefined,
        timeStyle: component.timeStyle ?? undefined,
    })?.text;
});

const icon = computed(() => {
    const own = items.value.length === 1 ? iconOf(items.value[0]) : undefined;
    const name = own ? (component.badge ? undefined : own) : component.icon;
    if (!name) return undefined;
    const color = component.iconColor ? colorClass(component.iconColor, 'text') : 'text-muted-foreground';
    return { name, class: cn('mt-0.5 size-4 shrink-0', color), 'aria-hidden': true as const };
});
const after = computed(() => component.iconPosition === 'after');
// The tooltip of a text that the entry cuts stands outside the paragraph, which can't hold it.
const cuts = computed(() => !!(component.words || component.limit));
</script>

<template>
    <p v-if="!items.length" class="text-sm text-muted-foreground">{{ component.placeholder ?? '—' }}</p>
    <div v-else class="flex min-w-0 flex-col items-start gap-1">
        <div class="flex max-w-full min-w-0 items-start gap-1.5 text-foreground">
            <Icon v-if="icon && !after" v-bind="icon" />
            <Tooltip v-if="dateTooltip">
                <TooltipTrigger class="relative min-w-0 hit-area cursor-default text-start">
                    <SharedTips v-if="cuts"><TextValues v-bind="values" /></SharedTips>
                    <TextValues v-else v-bind="values" />
                </TooltipTrigger>
                <TooltipContent>{{ dateTooltip }}</TooltipContent>
            </Tooltip>
            <SharedTips v-else-if="cuts"><TextValues v-bind="values" /></SharedTips>
            <TextValues v-else v-bind="values" />
            <Icon v-if="icon && after" v-bind="icon" />
        </div>
        <Button
            v-if="hidden > 0 && component.expandableLimitedList"
            variant="link"
            size="xs"
            :aria-expanded="expanded"
            @click="expanded = !expanded"
        >
            {{ expanded ? t('table.list.show_less') : t('table.list.show_more', { count: hidden }) }}
        </Button>
    </div>
</template>
