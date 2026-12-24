<script lang="ts">
import { iconGrid } from '@halogenhq/core/icon-grid';
import { createParts } from '@ui-sdk/vue/primitive';

const parts = createParts(iconGrid, { root: 'div', row: 'div', cell: 'div' });

const COLUMNS = 7;
const CELL_SIZE = 40;
</script>

<script setup lang="ts">
import { iconLabel, type Icon as IconName } from '@halogenhq/core';
import { SearchIcon } from '@lucide/vue';
import { ref, useTemplateRef, type ComponentPublicInstance } from 'vue';
import { useIcons } from '@/components/fields/use-icons';
import Icon from '@/components/icon.vue';
import { NameTip, SharedTips } from '@/components/patterns/tip';
import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';

const { url } = defineProps<{ url: string; label: string; chosen: IconName | null }>();
const emit = defineEmits<{ select: [icon: string] }>();
const t = useTranslator();
const grid = useTemplateRef<ComponentPublicInstance>('grid');
const search = ref('');
const { found, failed, loadMore } = useIcons(
    () => url,
    () => search.value.trim(),
);

function onKeydown(event: KeyboardEvent) {
    // Enter would submit the form around the field.
    if (event.key === 'Enter') event.preventDefault();
    if (event.key !== 'ArrowDown') return;
    event.preventDefault();
    elementOf(grid.value)?.querySelector<HTMLElement>('[role=gridcell][tabindex="0"]')?.focus();
}
</script>

<template>
    <InputGroup>
        <InputGroupAddon align="inline-start"><SearchIcon aria-hidden="true" /></InputGroupAddon>
        <InputGroupInput
            v-model:value="search"
            type="search"
            :aria-label="t('forms.fields.icon.search')"
            :placeholder="t('forms.fields.icon.search')"
            autocomplete="off"
            :spellcheck="false"
            @keydown="onKeydown"
        />
    </InputGroup>
    <!-- A search starts from the top. -->
    <parts.Root
        v-if="found && found.icons.length > 0"
        :key="found.search"
        ref="grid"
        v-slot="{ state }"
        :count="found.icons.length"
        :columns="COLUMNS"
        :cell-size="CELL_SIZE"
        :aria-label="label"
        class="relative h-60 max-w-full overflow-y-auto overscroll-contain"
        :style="{ width: `${COLUMNS * CELL_SIZE}px` }"
        @select="(icon: string) => emit('select', icon)"
        @end="loadMore"
    >
        <SharedTips>
            <div role="presentation" :style="{ height: `${state.size}px` }">
                <parts.Row
                    v-for="{ index, start } in state.rows"
                    :id="String(index)"
                    :key="index"
                    :index="index"
                    :start="start"
                    class="flex w-full"
                >
                    <NameTip
                        v-for="(icon, col) in found.icons.slice(index * COLUMNS, (index + 1) * COLUMNS)"
                        :key="icon"
                        :name="iconLabel(icon)"
                    >
                        <template #render="{ props, children }">
                            <parts.Cell
                                v-bind="props"
                                :id="`${index}:${col}`"
                                :value="icon"
                                :row="index"
                                :col="col"
                                :selected="icon === chosen"
                                :style="{ width: `${100 / COLUMNS}%`, height: `${CELL_SIZE}px` }"
                                class="flex cursor-pointer items-center justify-center rounded-md border border-transparent outline-none hover:bg-accent focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:ring-inset aria-selected:bg-accent aria-selected:text-accent-foreground"
                            >
                                <component :is="children" />
                            </parts.Cell>
                        </template>
                        <Icon :name="icon" aria-hidden="true" class="size-5" />
                    </NameTip>
                </parts.Row>
            </div>
        </SharedTips>
    </parts.Root>
    <p
        v-else
        :role="failed ? 'alert' : undefined"
        class="flex h-60 max-w-full items-center justify-center text-sm text-muted-foreground"
        :style="{ width: `${COLUMNS * CELL_SIZE}px` }"
    >
        <template v-if="failed">{{ t('forms.fields.icon.failed') }}</template>
        <template v-else>{{ found ? t('forms.fields.icon.empty') : t('forms.fields.select.searching') }}</template>
    </p>
</template>
