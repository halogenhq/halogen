<script setup lang="ts">
import type { TreePlace } from '@halogenhq/core/table';
import { ChevronRightIcon } from '@lucide/vue';
import { Button } from '@/components/patterns/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

defineProps<{
    place: TreePlace;
    title: string;
    // The row takes the focus, and its arrow keys open and close the branch. A row that moves has only this button.
    focusable: boolean;
}>();
defineEmits<{ toggle: [open: boolean] }>();
const t = useTranslator();
</script>

<template>
    <div data-tree-cell="" class="tree-cell" :style="{ '--tree-level': place.level - 1 }">
        <Button
            v-if="place.isBranch"
            type="button"
            variant="ghost"
            size="icon-xs"
            data-tree-toggle=""
            :tabindex="focusable ? undefined : -1"
            :aria-label="t(place.isOpen ? 'table.tree.hide' : 'table.tree.show', { title })"
            @click="$emit('toggle', !place.isOpen)"
        >
            <ChevronRightIcon
                aria-hidden="true"
                :class="cn('transition-transform duration-100', place.isOpen ? 'rotate-90' : 'rtl:rotate-180')"
            />
        </Button>
        <span v-else aria-hidden="true" data-tree-toggle="" class="size-6 shrink-0" />
        <div class="min-w-0 flex-1">
            <slot />
            <span v-if="place.isParentHidden" class="block text-xs text-muted-foreground">{{
                t('table.tree.hidden_parent')
            }}</span>
        </div>
    </div>
</template>
