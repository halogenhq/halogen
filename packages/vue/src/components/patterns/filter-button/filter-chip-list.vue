<script lang="ts">
import { focusList, focusNeighbour } from '@halogenhq/core/table';

export interface FilterChip {
    key: string;
    label: string;
    // Removes what the chip says, or `null` for a chip that stays, as a fixed filter's.
    onRemove?: (() => void) | null;
    class?: string;
}

// The next chip, or the one before it, takes the focus of one that goes, and the list the last one's.
function passFocus(remove: HTMLElement) {
    if (!focusNeighbour(remove, '[data-filter-chip-remove]'))
        focusList(remove.closest<HTMLElement>('[data-halogen-table]'));
}
</script>

<script setup lang="ts" generic="Chip extends FilterChip">
import { XIcon } from '@lucide/vue';
import { Button } from '@/components/patterns/button';
import { badgeVariants } from '@/components/ui/badge';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

const { chips } = defineProps<{ chips: Chip[] }>();
defineSlots<{ editor?: (scope: { chip: Chip }) => unknown }>();
const t = useTranslator();

function remove(chip: Chip, event: MouseEvent) {
    passFocus(event.currentTarget as HTMLElement);
    chip.onRemove?.();
}
</script>

<template>
    <ul
        class="flex min-w-0 flex-wrap items-center gap-1.5 pointer-coarse:gap-y-2"
        :aria-label="t('table.filters.label')"
    >
        <li
            v-for="chip in chips"
            :key="chip.key"
            :class="
                cn(
                    badgeVariants({ variant: 'outline' }),
                    'relative h-6 max-w-full justify-start overflow-visible pe-0.5 pointer-coarse:h-9',
                    chip.class,
                )
            "
        >
            <slot name="editor" :chip="chip">
                <span class="min-w-0 truncate">{{ chip.label }}</span>
            </slot>
            <Button
                v-if="chip.onRemove"
                variant="ghost"
                size="icon-xs"
                class="size-5 rounded-full"
                :aria-label="t('table.filters.remove', { indicator: chip.label })"
                data-filter-chip-remove=""
                @click="(event: MouseEvent) => remove(chip, event)"
            >
                <XIcon aria-hidden="true" />
            </Button>
        </li>
    </ul>
</template>
