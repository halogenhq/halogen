<script setup lang="ts">
import { isSelecting } from '@halogenhq/core/table';
import { computed, inject, type ComponentPublicInstance } from 'vue';
import { useRows } from '@/components/table/data-table-cells';
import { useIsOnCard } from '@/components/table/list-frame';
import { SELECTION_PLACE } from '@/components/table/selection-place';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// Cards have no header to hold the page's checkbox and the selection's bar, so a row over them does. It shows before a
// record is selected too, so that selecting one moves no card.
const { sticky, below } = defineProps<{
    // Under the page's top bar as the list scrolls, but in a dialog, whose rows scroll under its own heading.
    sticky: boolean;
    // Under a board, whose cards then stay in place as it shows, at the window's end, over a phone's bar of page actions.
    below?: boolean;
}>();
// The page's checkbox, which a list without a selectable record leaves out.
defineSlots<{ selectPage?: () => unknown }>();
const t = useTranslator();
const rows = useRows();
const bar = inject(SELECTION_PLACE)!;
const setBar = (element: ComponentPublicInstance | Element | null) => (bar.place.value = element as HTMLElement | null);
const isOnCard = useIsOnCard();
const isBand = computed(() => isOnCard && !below);
const selecting = computed(() => bar.shows() && isSelecting(rows.selected));
</script>

<template>
    <div
        :data-list-selection="selecting && sticky && !below ? '' : undefined"
        :class="
            cn(
                'flex h-9 min-w-0 items-center gap-2 print:hidden',
                isBand && 'h-11 border-t bg-card-muted px-4',
                !$slots.selectPage && !selecting && 'hidden',
                selecting && sticky && !below && cn('sticky top-(--sticky-offset) z-10', !isBand && 'bg-background'),
                selecting &&
                    below &&
                    'sticky bottom-(--toast-offset-bottom) z-10 mx-4 h-auto rounded-xl border bg-popover p-1.5 shadow-lg',
            )
        "
    >
        <label v-if="$slots.selectPage" class="flex flex-none items-center gap-2 text-sm text-muted-foreground">
            <slot name="selectPage" />
            <template v-if="!selecting">{{ t('table.selection.select_page') }}</template>
        </label>
        <div v-if="bar.shows()" :ref="setBar" class="flex min-w-0 flex-1 empty:hidden" />
    </div>
</template>
