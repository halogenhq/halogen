<script lang="ts">
import type { ColumnSpan, Component } from '@halogenhq/core';

// A formatted text without a label reads as the card's own, between rules that part it from the entries around it.
const ARTICLE = 'not-first:border-t not-first:pt-5 not-last:border-b not-last:pb-5';
</script>

<script setup lang="ts">
import {
    entrySpan,
    isBuiltin,
    isCustomEntry,
    isCustomLayout,
    isEntry,
    isLayout,
    isStaticContent,
    placement,
    shownComponents,
} from '@halogenhq/core';
import { fallbackLocale } from '@halogenhq/core/content-locales';
import { gridColumns, gridItem, type PerSize } from '@halogenhq/core/grid';
import { isArticle } from '@halogenhq/core/value-look';
import { computed, type CSSProperties } from 'vue';
import { EntryView } from '@/components/entries/entry';
import { GridLayout } from '@/components/fields/grid';
import CustomLayoutView from '@/components/layouts/custom-layout.vue';
import StaticContentView from '@/components/layouts/static-content.vue';
import UnknownComponent from '@/components/unknown-component.vue';
import { cn } from '@/lib/cn';
import { ContextSlot, type InfolistContext } from './context';
import InfolistLayout from './infolist-layout.vue';

// `fallback` is the span of a component without a `columnSpan`, where a short fact still takes one column. An infolist
// holds no fields, so a field shows nothing.
const { components, columns, fallback, context } = defineProps<{
    components: Component[];
    columns: PerSize<number>;
    fallback: ColumnSpan;
    context: InfolistContext;
}>();

const ONE = gridColumns({});

const items = computed(() =>
    shownComponents(components, 'view').flatMap((component, index) => {
        if (isCustomEntry(component)) {
            const { className, style } = gridItem(columns, component, fallback);
            return { kind: 'custom-entry' as const, key: `entry-${component.name}`, component, className, style };
        }
        if (isCustomLayout(component)) {
            const { className, style } = gridItem(columns, component, fallback);
            const children = shownComponents(component.children, 'view');
            return { kind: 'custom-layout' as const, key: `layout-${index}`, component, children, className, style };
        }
        if (!isBuiltin(component)) return { kind: 'unknown' as const, key: `${index}`, name: component.component };
        const span = fallback === 'full' && isEntry(component) ? entrySpan(component) : fallback;
        const { className, style } = gridItem(columns, placement(component), span);
        if (isLayout(component))
            return { kind: 'layout' as const, key: `layout-${index}`, component, className, style };
        if (isEntry(component))
            return { kind: 'entry' as const, key: `entry-${component.name}`, component, className, style };
        if (isStaticContent(component))
            return { kind: 'content' as const, key: `content-${index}`, component, className, style };
        return [];
    }),
);
</script>

<template>
    <template v-for="item in items" :key="item.key">
        <div v-if="item.kind === 'unknown'" class="col-span-full"><UnknownComponent :name="item.name" /></div>
        <div
            v-else-if="item.kind === 'custom-entry'"
            :class="cn('min-w-0', item.className)"
            :style="item.style as CSSProperties"
        >
            <EntryView
                :component="item.component"
                :value="context.values[item.component.name]"
                :url="context.urls[item.component.name]"
                :values="context.values"
                :id-prefix="context.idPrefix"
            />
        </div>
        <div
            v-else-if="item.kind === 'custom-layout'"
            :class="cn('min-w-0', item.className)"
            :style="item.style as CSSProperties"
        >
            <!-- Each component it holds is a slot of its own, in a grid of one column. -->
            <CustomLayoutView :component="item.component" :components="item.children">
                <template #child="{ child }">
                    <GridLayout :columns="ONE">
                        <InfolistItems :components="[child]" :columns="ONE" fallback="full" :context="context" />
                    </GridLayout>
                </template>
            </CustomLayoutView>
        </div>
        <div
            v-else-if="item.kind === 'layout'"
            :class="cn('min-w-0', item.className)"
            :style="item.style as CSSProperties"
        >
            <InfolistLayout :component="item.component" :context="context" />
        </div>
        <div
            v-else-if="item.kind === 'content'"
            :class="cn('min-w-0', item.className)"
            :style="item.style as CSSProperties"
        >
            <StaticContentView :component="item.component" />
        </div>
        <div
            v-else
            :class="cn('min-w-0', item.className, context.nested && isArticle(item.component) && ARTICLE)"
            :style="item.style as CSSProperties"
        >
            <EntryView
                :component="item.component"
                :value="context.values[item.component.name]"
                :url="context.urls[item.component.name]"
                :id-prefix="context.idPrefix"
                :values="context.values"
                :fallback="fallbackLocale(context.values, item.component.name)"
                :nested="context.nested"
            >
                <template v-if="context.suffixAction" #suffixAction="scope">
                    <ContextSlot :draw="context.suffixAction" :scope="scope" />
                </template>
                <template #schema="schema">
                    <GridLayout :columns="schema.columns" :fits="schema.fits">
                        <InfolistItems
                            :components="schema.components"
                            :columns="schema.columns"
                            :fallback="1"
                            :context="{
                                ...context,
                                values: schema.states.values,
                                urls: schema.states.urls,
                                idPrefix: `${context.idPrefix ?? ''}${item.component.name}.${schema.index}.`,
                                suffixAction: undefined,
                            }"
                        />
                    </GridLayout>
                </template>
            </EntryView>
        </div>
    </template>
</template>
