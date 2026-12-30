<script setup lang="ts">
import type { Icon, TextEntry } from '@halogenhq/core';
import { type TextFormat, FONT_WEIGHTS } from '@halogenhq/core/value-look';
import { computed } from 'vue';
import { FONT_FAMILIES, LINE_CLAMP, lines, TEXT_SIZES, TextItem } from '@/components/columns/text-column';
import { cn } from '@/lib/cn';

// The value as its entry lays it out: as HTML, as bullet points, or as a line or a list of its items.
const { component, items, more, linked, iconOf } = defineProps<{
    component: TextEntry;
    items: unknown[];
    // What stands for the items that the list leaves out.
    more?: string;
    linked: boolean;
    iconOf: (item: unknown) => Icon | undefined;
}>();

const instant = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}/;

const format = (item: unknown): TextFormat => ({
    ...component,
    linked,
    badgeIcon: iconOf(item),
    format: component.format ?? (typeof item === 'string' && instant.test(item) ? 'dateTime' : undefined),
});
const type = computed(() =>
    cn(
        TEXT_SIZES[component.size ?? 'sm'],
        // On the baseline of the values beside it.
        component.size === 'xs' && 'leading-5',
        component.weight && FONT_WEIGHTS[component.weight],
        component.fontFamily && FONT_FAMILIES[component.fontFamily],
    ),
);
const unwrapped = computed(() => component.wrap === false);
const clamp = computed(() => (component.lineClamp ? lines(component.lineClamp) : undefined));
const clamped = computed(() => (!component.list && !component.badge && !unwrapped.value ? clamp.value : undefined));
</script>

<template>
    <!-- The server rendered the Markdown, or took the HTML, and sanitized it with the rich editor's allow-list. -->
    <div
        v-if="component.html"
        :class="cn('rich-content min-w-0', type, clamp && LINE_CLAMP)"
        :style="clamp"
        v-html="String(items[0])"
    />
    <ul
        v-else-if="component.bulleted"
        :class="cn('flex list-disc flex-col gap-1 ps-5 marker:text-muted-foreground', type)"
    >
        <li v-for="(item, index) in items" :key="index"><TextItem :format="format(item)" :item="item" last /></li>
        <li v-if="more" class="list-none">
            <span class="text-muted-foreground">{{ more }}</span>
        </li>
    </ul>
    <p
        v-else
        :class="
            cn(
                'min-w-0',
                unwrapped ? 'truncate' : 'break-words whitespace-pre-line',
                component.list ? 'flex flex-col items-start gap-1' : component.badge && 'flex flex-wrap gap-1',
                type,
                clamped && LINE_CLAMP,
            )
        "
        :style="clamped"
    >
        <TextItem
            v-for="(item, index) in items"
            :key="index"
            :format="format(item)"
            :item="item"
            :last="!!component.list || index === items.length - 1"
        />
        <template v-if="more">{{ ' ' }}<span class="text-muted-foreground">{{ more }}</span></template>
    </p>
</template>
