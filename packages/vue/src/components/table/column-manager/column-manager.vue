<script setup lang="ts">
import {
    foldSearch,
    orderedColumns,
    sameLayout,
    withMoved,
    withOrder,
    withPinned,
    withVisibility,
    withWidth,
    type Column,
    type TableLayout,
} from '@halogenhq/core';
import { PinIcon, SearchIcon } from '@lucide/vue';
import { computed, nextTick, ref, useId } from 'vue';
import { SortableHandle, SortableInstructions, SortableItem, SortableList } from '@/components/fields/sortable';
import { Button } from '@/components/patterns/button';
import { Checkbox } from '@/components/ui/checkbox';
import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group';
import { Label } from '@/components/ui/label';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import ColumnOptions from './column-options.vue';

// As many columns as a list shows without a search.
const SEARCHED_FROM = 10;

const PLACE = 'flex min-h-8 items-center gap-2 rounded-md px-1 has-[label:hover]:bg-muted';

// The columns in the table's order, which each change lays out at once.
const { columns, layout, defaultLayout, measure, title } = defineProps<{
    columns: Column[];
    layout: TableLayout;
    // What Reset returns to.
    defaultLayout: TableLayout;
    // Pinning a column keeps the width it renders at.
    measure: (id: string) => number | undefined;
    // The table keeps the column that names each row after the pinned ones while the viewer doesn't pin it.
    title?: string;
}>();
const emit = defineEmits<{ layout: [layout: TableLayout] }>();
const t = useTranslator();
const id = useId();
const search = ref('');
const byName = computed(() => new Map(columns.map((column) => [column.name, column])));
const names = computed(() => columns.map((column) => column.name));
const kept = computed(() =>
    title !== undefined && names.value.includes(title) && !layout.pinned.includes(title) ? title : undefined,
);
const ordered = computed(() => withKept(orderedColumns(layout, names.value), kept.value));
const movable = computed(() => names.value.filter((name) => name !== kept.value));
const wanted = computed(() => foldSearch(search.value.trim()));
const found = computed(() =>
    ordered.value.filter((name) => foldSearch(byName.value.get(name)!.label).includes(wanted.value)),
);
// A drag among the columns that a search found says nothing of the others.
const sorts = computed(() => wanted.value === '' && movable.value.length > 1);

function withKept(order: string[], name: string | undefined) {
    if (name === undefined) return order;
    const rest = order.filter((other) => other !== name);
    const at = rest.filter((other) => layout.pinned.includes(other)).length;
    return [...rest.slice(0, at), name, ...rest.slice(at)];
}
const rowsOf = (order: string[]) =>
    withKept(order, found.value.includes(kept.value ?? '') ? kept.value : undefined).map((name) => {
        const isKept = name === kept.value;
        return { ...byName.value.get(name)!, isKept, isPinned: isKept || layout.pinned.includes(name) };
    });
// A pinned column moves among the pinned ones, and any other among the rest.
const groupOf = (name: string) =>
    ordered.value.filter(
        (other) => other !== kept.value && layout.pinned.includes(other) === layout.pinned.includes(name),
    );

// The column moves among the others, which takes the focus off its button.
async function pin({ name, isPinned }: { name: string; isPinned: boolean }, event: MouseEvent) {
    const button = event.currentTarget as HTMLElement;
    emit('layout', withPinned(layout, name, !isPinned, measure(name)));
    await nextTick();
    if (document.activeElement === document.body) button.focus();
}
</script>

<template>
    <section :aria-labelledby="`${id}-heading`" class="flex flex-col gap-2">
        <div class="flex min-h-7 items-center justify-between gap-2">
            <h3 :id="`${id}-heading`" class="text-sm font-medium">{{ t('table.columns') }}</h3>
            <Button
                v-if="!sameLayout(layout, defaultLayout, columns)"
                variant="ghost"
                size="sm"
                class="-me-2.75"
                @click="emit('layout', defaultLayout)"
            >
                {{ t('table.layout.reset') }}
            </Button>
        </div>
        <InputGroup v-if="columns.length >= SEARCHED_FROM">
            <InputGroupInput
                v-model="search"
                :aria-label="t('table.layout.search')"
                :placeholder="t('table.layout.search')"
            />
            <InputGroupAddon><SearchIcon aria-hidden="true" /></InputGroupAddon>
        </InputGroup>
        <SortableInstructions :id="`${id}-instructions`" />
        <p v-if="found.length === 0" role="status" class="py-2 text-sm text-muted-foreground">
            {{ t('table.layout.no_columns') }}
        </p>
        <SortableList
            :keys="found.filter((name) => name !== kept)"
            class="-mx-1 flex flex-col"
            @reorder="(order) => emit('layout', withOrder(layout, order))"
        >
            <template #render="{ props, children }">
                <ul v-bind="props" :aria-labelledby="`${id}-heading`">
                    <component :is="children" />
                </ul>
            </template>
            <template #default="{ order }">
                <component
                    :is="column.isKept ? 'li' : SortableItem"
                    v-for="column in rowsOf(order)"
                    :key="column.name"
                    v-bind="column.isKept ? {} : { value: column.name }"
                    :data-column="column.name"
                    :class="cn(PLACE, !column.isKept && 'data-dragging:bg-popover')"
                >
                    <template v-if="!column.isKept" #render="{ props, children }">
                        <li v-bind="props"><component :is="children" /></li>
                    </template>
                    <template #default>
                        <template v-if="sorts">
                            <span v-if="column.isKept" class="size-6 shrink-0" />
                            <SortableHandle
                                v-else
                                :value="column.name"
                                :label="column.label"
                                :instructions="`${id}-instructions`"
                                size="xs"
                                class="relative hit-area text-muted-foreground"
                            />
                        </template>
                        <Checkbox
                            :id="`${id}-${column.name}`"
                            :checked="layout.columnVisibility[column.name] !== false"
                            :disabled="!column.toggleable"
                            @update:checked="
                                (checked: boolean | 'indeterminate') =>
                                    emit('layout', withVisibility(layout, column.name, checked === true))
                            "
                        />
                        <Label
                            :for="`${id}-${column.name}`"
                            class="min-w-0 flex-1 self-stretch py-1.5 leading-5 font-normal"
                        >
                            <span class="truncate">{{ column.label }}</span>
                        </Label>
                        <!-- A disabled one keeps the focus, so that its tooltip shows. -->
                        <Tooltip type="label"
                            ><TooltipTrigger>
                                <template #render="{ props, children }">
                                    <Button
                                        v-bind="props"
                                        :aria-label="t('table.layout.pin', { label: column.label })"
                                        :variant="column.isPinned ? 'secondary' : 'ghost'"
                                        size="icon-xs"
                                        :aria-pressed="column.isPinned"
                                        :disabled="column.isKept"
                                        focusable-when-disabled
                                        @click="(event: MouseEvent) => pin(column, event)"
                                    >
                                        <component :is="children" />
                                    </Button>
                                </template>
                                <PinIcon aria-hidden="true" /> </TooltipTrigger
                            ><TooltipContent>{{
                                t('table.layout.pin', { label: column.label })
                            }}</TooltipContent></Tooltip
                        >
                        <ColumnOptions
                            :label="column.label"
                            :width="layout.columnSizing[column.name]"
                            :group="groupOf(column.name)"
                            :name="column.name"
                            @width="(width) => emit('layout', withWidth(layout, column.name, width))"
                            @move="(offset) => emit('layout', withMoved(layout, movable, column.name, offset))"
                        />
                    </template>
                </component>
            </template>
        </SortableList>
    </section>
</template>
