<script setup lang="ts">
import type { Fold } from '@halogenhq/core/list-fields';
import { ChevronDownIcon } from '@lucide/vue';
import { computed, ref, useId, useTemplateRef, watch, type ComponentPublicInstance } from 'vue';
import { Button } from '@/components/patterns/button';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import { FieldError } from '@/components/ui/field';
import { cn } from '@/lib/cn';
import { elementOf } from '@/lib/element-of';
import { useOpenOnInvalid } from '@/lib/use-open-on-invalid';

const { collapsible, collapsed, fold, invalid } = defineProps<{
    heading: string;
    collapsible: boolean;
    collapsed: boolean;
    fold?: Fold;
    compact?: boolean;
    // One of the item's fields has an error, which expands it.
    invalid: boolean;
    // The error of the item itself, such as one that isn't an object.
    error?: string;
    errorId: string;
}>();
defineSlots<{
    default?: () => unknown;
    // Such as a block's icon.
    icon?: () => unknown;
    // In a list that reorders.
    handle?: () => unknown;
    actions?: () => unknown;
}>();
const headingId = useId();
const root = useTemplateRef<ComponentPublicInstance>('root');

const open = ref(!collapsed || invalid);
const expanded = computed(() => open.value || !collapsible);
watch(
    () => fold,
    (next) => {
        if (next) open.value = next.open;
    },
);
watch(
    () => invalid,
    (isInvalid) => {
        if (isInvalid) open.value = true;
    },
);
useOpenOnInvalid(
    () => elementOf(root.value),
    () => {
        if (expanded.value) return false;
        return (open.value = true);
    },
);
</script>

<template>
    <Collapsible
        ref="root"
        :open="expanded"
        role="group"
        :aria-labelledby="headingId"
        :data-invalid="invalid || undefined"
        class="rounded-lg border bg-card text-card-foreground data-invalid:border-destructive"
        @update:open="(next: boolean) => (open = next)"
    >
        <div
            :class="cn('flex items-center gap-1 pe-1.5', compact ? 'py-1 ps-1.5' : 'py-1.5', !$slots.handle && 'ps-3')"
        >
            <slot name="handle" />
            <slot name="icon" />
            <span :id="headingId" class="min-w-0 flex-1 truncate text-sm font-medium"><bdi>{{ heading }}</bdi></span>
            <slot name="actions" />
            <CollapsibleTrigger v-if="collapsible" :aria-label="heading">
                <template #render="{ props, children }">
                    <Button v-bind="props" type="button" variant="ghost" size="icon-sm">
                        <component :is="children" />
                    </Button>
                </template>
                <ChevronDownIcon aria-hidden="true" :class="cn('transition-transform', expanded && 'rotate-180')" />
            </CollapsibleTrigger>
        </div>
        <CollapsibleContent keep-mounted>
            <div :class="cn('grid grid-cols-1 border-t', compact ? 'gap-1.5 p-2' : 'gap-2 p-3')">
                <slot />
                <FieldError v-if="error" :id="errorId">{{ error }}</FieldError>
            </div>
        </CollapsibleContent>
    </Collapsible>
</template>
