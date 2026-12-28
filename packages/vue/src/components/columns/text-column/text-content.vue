<script setup lang="ts">
import type { TextColumn } from '@halogenhq/core';
import { type TextFormat, FONT_WEIGHTS } from '@halogenhq/core/value-look';
import { computed } from 'vue';
import CutText from './cut-text.vue';
import { CELL_ITEMS, FONT_FAMILIES, LINE_CLAMP, lines, TEXT_SIZES } from './text';
import TextItem from './text-item.vue';
import { cn } from '@/lib/cn';

// The value as its column lays it out: as HTML, as bullet points, or as a line or a list of its items.
const { column, state, format, items, more, truncate, withTooltip } = defineProps<{
    column: TextColumn;
    state: unknown;
    format: (item: unknown) => TextFormat;
    items: unknown[];
    // What stands for the items that the list leaves out.
    more?: string;
    truncate: boolean;
    withTooltip: boolean;
}>();

// A table narrows a text that wraps to its longest word before it scrolls, so the text keeps a readable measure.
const WRAPPED = 'whitespace-normal group-data-fluid/cell:min-w-64';

const clamp = computed(() => (column.lineClamp ? lines(column.lineClamp) : undefined));
const type = computed(() =>
    cn(
        column.size && TEXT_SIZES[column.size],
        column.weight && FONT_WEIGHTS[column.weight],
        column.fontFamily && FONT_FAMILIES[column.fontFamily],
    ),
);
// Wrapped text flows as lines, which `lineClamp` counts, rather than as a row of boxes, and so does cut text, whose last
// line the ellipsis ends.
const layout = computed(() => {
    if (column.list) return cn('flex flex-col gap-1', CELL_ITEMS);
    if (column.wrap) return cn('block break-words', WRAPPED);
    return truncate ? 'block truncate' : 'inline-flex flex-wrap items-center gap-1';
});
const isCut = computed(() => truncate && !withTooltip && !column.list && !column.wrap);
const line = computed(() =>
    isCut.value
        ? { of: [items, more, type.value], class: type.value }
        : {
              'data-cell-list': column.list ? '' : undefined,
              class: cn(layout.value, type.value, column.wrap && clamp.value && LINE_CLAMP),
              style: column.wrap ? clamp.value : undefined,
          },
);
</script>

<template>
    <!-- The server rendered the Markdown, or took the HTML, and sanitized it with the rich editor's allow-list. -->
    <div
        v-if="column.html"
        :class="cn('rich-content', WRAPPED, type, clamp && LINE_CLAMP)"
        :style="clamp"
        v-html="String(state)"
    />
    <ul
        v-else-if="column.bulleted"
        :class="cn('flex list-disc flex-col gap-1 ps-5 marker:text-muted-foreground', type)"
    >
        <li v-for="(item, index) in items" :key="index"><TextItem :format="format(item)" :item="item" last /></li>
        <li v-if="more" class="list-none">
            <span class="text-muted-foreground">{{ more }}</span>
        </li>
    </ul>
    <component :is="isCut ? CutText : 'span'" v-else v-bind="line">
        <TextItem
            v-for="(item, index) in items"
            :key="index"
            :format="format(item)"
            :item="item"
            :last="!!column.list || index === items.length - 1"
        />
        <!-- The space stands where the boxes flow as text, as in a card's title. -->
        <template v-if="more">{{ ' ' }}<span class="text-muted-foreground">{{ more }}</span></template>
    </component>
</template>
