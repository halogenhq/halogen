<script setup lang="ts">
import { cellState, inCurrency, type ResourceRecord, type TextColumn } from '@halogenhq/core';
import { fallbackLocale } from '@halogenhq/core/content-locales';
import { formatDate } from '@halogenhq/core/formatted-date';
import type { TextFormat } from '@halogenhq/core/value-look';
import { computed, ref, useSlots } from 'vue';
import CellLink from '@/components/columns/cell-link.vue';
import { CELL_DESCRIPTION, CELL_ITEMS, useRecords } from './text';
import TextContent from './text-content.vue';
import ValueTip from '@/components/columns/value-tip.vue';
import { Button } from '@/components/patterns/button';
import FallbackLocale from '@/components/patterns/fallback-locale.vue';
import Peek from '@/components/peek.vue';
import { cn } from '@/lib/cn';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

// A text cell's value with its link, its tooltip and its card, over its description and its list's button.
const { column, record, state, items, iconOf, truncate, description } = defineProps<{
    column: TextColumn;
    record: ResourceRecord;
    state: unknown;
    items: unknown[];
    // The icon in an item's badge.
    iconOf: (item: unknown) => TextColumn['icon'];
    truncate: boolean;
    description?: string;
}>();

const slots = useSlots();
const t = useTranslator();
const timeZone = useTimeZone();
const locale = useFormattingLocale();
const records = useRecords();

const own = computed(() => cellState(record, column.name));

const expanded = ref(false);
const limited = computed(() => (column.limitList && !expanded.value ? items.slice(0, column.limitList) : items));
const hidden = computed(() => (column.limitList ? items.length - column.limitList : 0));
const more = computed(() =>
    hidden.value > 0 && !column.expandableLimitedList ? t('table.list.more', { count: hidden.value }) : undefined,
);

const dateTooltip = computed(() => {
    if (!column.dateTooltip || typeof state !== 'string') return undefined;
    if (column.dateTooltip === 'since') records();
    return formatDate(state, {
        format: column.dateTooltip,
        locale: locale.value,
        timeZone: column.timezone ?? timeZone.value,
        dateStyle: column.dateStyle ?? undefined,
        timeStyle: column.timeStyle ?? undefined,
    })?.text;
});
const tooltip = computed(() => own.value?.tooltip ?? column.tooltip ?? dateTooltip.value);

const content = computed(() => {
    const format = (item: unknown): TextFormat => ({
        ...inCurrency(column, own.value?.currency),
        ...(own.value?.color && { colors: [], color: own.value.color }),
        linked: !!slots.link || !!tooltip.value,
        badgeIcon: iconOf(item),
    });
    return {
        column,
        state,
        format,
        items: limited.value,
        more: more.value,
        truncate,
        withTooltip: !!tooltip.value,
    };
});
const fallback = computed(() => fallbackLocale(record, column.name));
</script>

<template>
    <span :class="cn('inline-flex flex-col', CELL_ITEMS, truncate && 'min-w-0 *:max-w-full')">
        <Peek
            :url="own?.peek"
            :label="column.label"
            :beside="!!$slots.link || !!tooltip || !!column.html || !!column.phone"
            :class="truncate ? 'block max-w-full' : undefined"
        >
            <CellLink>
                <template v-if="$slots.link" #link="scope"><slot name="link" v-bind="scope" /></template>
                <!-- Its line is shorter than a target, which core's hit area makes up: 24 px with a mouse, 44 px on a
                    coarse pointer. -->
                <ValueTip
                    :text="tooltip"
                    :in-link="!!$slots.link"
                    :class="cn('relative hit-area cursor-default text-start', truncate && 'block max-w-full')"
                >
                    <span v-if="fallback" class="inline-flex max-w-full items-center gap-1.5">
                        <TextContent v-bind="content" />
                        <FallbackLocale :locale="fallback" />
                    </span>
                    <TextContent v-else v-bind="content" />
                </ValueTip>
            </CellLink>
        </Peek>
        <span
            v-if="description"
            data-cell-description=""
            :class="
                cn('text-[0.8125rem]/4.5 font-normal text-muted-foreground', truncate ? 'truncate' : CELL_DESCRIPTION)
            "
            ><bdi>{{ description }}</bdi></span
        >
        <!-- Without the button's own padding and border, its words start where the list's do. -->
        <Button
            v-if="hidden > 0 && column.expandableLimitedList"
            variant="link"
            size="xs"
            class="-mx-px px-0"
            :aria-expanded="expanded"
            @click="expanded = !expanded"
        >
            {{ expanded ? t('table.list.show_less') : t('table.list.show_more', { count: hidden }) }}
        </Button>
    </span>
</template>
