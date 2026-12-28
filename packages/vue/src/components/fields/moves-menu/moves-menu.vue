<script setup lang="ts">
import { MoreHorizontalIcon } from '@lucide/vue';
import { keepFocus } from '@ui-sdk/core';
import { shallowRef } from 'vue';
import { Button } from '@/components/patterns/button';
import { DropdownMenu, DropdownMenuContent, DropdownMenuTrigger } from '@/components/ui/dropdown-menu';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';
import { useIsBelow } from '@/lib/use-breakpoint';

// A row's own menu, whose items do what a drag does for who can't drag.
defineProps<{ title: string }>();
const t = useTranslator();
const phone = useIsBelow('sm');
const trigger = shallowRef<HTMLElement | null>(null);

// A row that moves takes its menu's button along in the page, which drops the focus that the closing menu gave back.
function hold(open: boolean) {
    if (!open) keepFocus(() => trigger.value ?? undefined);
}
</script>

<template>
    <div class="flex justify-end">
        <DropdownMenu :presentation="phone ? 'sheet' : 'popover'" @open-change="hold">
            <DropdownMenuTrigger :ref="(drawn) => (trigger = elementOf(drawn as never))">
                <template #render="{ props, children }">
                    <Button
                        variant="ghost"
                        size="icon-sm"
                        v-bind="props"
                        :aria-label="t('table.actions.open_for', { title })"
                    >
                        <component :is="children" />
                    </Button>
                </template>
                <MoreHorizontalIcon aria-hidden="true" />
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" class="responsive-dialog data-[presentation=popover]:w-max!">
                <slot />
            </DropdownMenuContent>
        </DropdownMenu>
    </div>
</template>
