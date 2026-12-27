<script setup lang="ts">
import {
    TriggerMenuContent,
    TriggerMenuEmpty,
    TriggerMenuItem,
    TriggerMenuList,
    TriggerMenuSeparator,
    TriggerMenuStatus,
    type TriggerMenuDataItem,
} from '@ui-sdk/vue/trigger-menu';
import { useTranslator } from '@/lib/i18n';

// The suggestions of a Trigger Menu, such as the users an `@` mentions: a polite status that says how many match or
// that they load, in the panel's language, and the list at the caret, in the top layer, drawn as the registry draws a
// menu. The menu above it holds the triggers and the editor. `apart` is the value of an item that is no user: it comes
// first, with its icon and a line under it.
const { label, empty, apart } = defineProps<{ label: string; empty: string; apart?: string }>();
defineSlots<{ icon?: () => unknown }>();
const t = useTranslator();
</script>

<template>
    <TriggerMenuStatus v-slot="{ state }" class="sr-only">{{
        state.loading ? t('controls.pending') : state.count > 0 ? t('controls.results', { count: state.count }) : ''
    }}</TriggerMenuStatus>
    <TriggerMenuContent
        align="start"
        :side-offset="4"
        class="max-h-(--available-height) min-w-48 overflow-y-auto rounded-lg bg-popover p-1 text-sm text-popover-foreground shadow-md ring-1 ring-foreground/10 outline-none"
    >
        <TriggerMenuEmpty v-slot="{ state }" class="px-1.5 py-1 text-muted-foreground">
            <template v-if="state.empty">{{ state.loading ? t('controls.pending') : empty }}</template>
        </TriggerMenuEmpty>
        <TriggerMenuList v-slot="{ state }" :aria-label="label" class="aria-busy:opacity-60">
            <template v-for="(item, at) in state.items as TriggerMenuDataItem[]" :key="item.value">
                <TriggerMenuItem
                    :value="item.value"
                    :label="item.label"
                    class="flex cursor-default items-center gap-1.5 rounded-md px-1.5 py-1 select-none data-disabled:opacity-50 data-highlighted:bg-accent data-highlighted:text-accent-foreground"
                >
                    <slot v-if="item.value === apart" name="icon" />
                    {{ item.label }}
                </TriggerMenuItem>
                <TriggerMenuSeparator
                    v-if="item.value === apart && at < state.items.length - 1"
                    class="-mx-1 my-1 h-px bg-border"
                />
            </template>
        </TriggerMenuList>
    </TriggerMenuContent>
</template>
