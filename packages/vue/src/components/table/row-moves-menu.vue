<script setup lang="ts">
import { MoreHorizontalIcon } from '@lucide/vue';
import { Button } from '@/components/patterns/button';
import { DropdownMenu, DropdownMenuContent, DropdownMenuTrigger } from '@/components/ui/dropdown-menu';
import { useTranslator } from '@/lib/i18n';
import { useIsBelow } from '@/lib/use-breakpoint';

// A row's own menu while the rows move, whose items do what a drag does for who can't drag.
defineProps<{ title: string }>();
const t = useTranslator();
const phone = useIsBelow('sm');
</script>

<template>
    <div class="flex justify-end">
        <DropdownMenu :presentation="phone ? 'sheet' : 'popover'">
            <DropdownMenuTrigger>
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
