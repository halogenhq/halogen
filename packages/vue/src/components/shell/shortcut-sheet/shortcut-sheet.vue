<script setup lang="ts">
import { type KeyBinding, availableKeys, pageKeyBindings, writeSingleKeys } from '@halogenhq/core';
import { CARD_KEYS, CELL_KEYS, ROW_KEYS, TREE_KEYS } from '@halogenhq/core/rows';
import { shortcuts } from '@ui-sdk/vue/shortcuts';
import { computed, shallowRef, useId, watch } from 'vue';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Field, FieldContent, FieldDescription, FieldLabel } from '@/components/ui/field';
import { Switch } from '@/components/ui/switch';
import { useTranslator } from '@/lib/i18n';
import { useRegisteredKeyBindings, useSingleKeyShortcuts } from '@/lib/use-key-bindings';
import { useHasNavigation } from '@/lib/use-row-navigation';
import { SIDEBAR_KEYS, useShellSidebar } from '@/lib/use-shell-sidebar';
import ShortcutList, { type Listed } from './shortcut-list.vue';

// The rows' and the cards' keys run only while one has the focus, so the switch that turns single-key shortcuts off
// (WCAG 2.1.4) leaves them on.
const open = defineModel<boolean>('open', { required: true });
const t = useTranslator();
const bindings = useRegisteredKeyBindings();
const singleKeys = useSingleKeyShortcuts();
const switchId = useId();
const hasRows = useHasNavigation('rows');
const hasLinks = useHasNavigation('links');
const hasBranches = useHasNavigation('branches');
const hasCells = useHasNavigation('cells');
const hasCards = useHasNavigation('cards');

// The bindings that UI SDK would run at this moment, with the keys that the single-key setting leaves them.
function runnable(): KeyBinding[] {
    const running = shortcuts.list();
    return bindings.value.flatMap((binding) => {
        const keys = availableKeys(binding.keys);
        const runs =
            keys !== '' &&
            binding.isEnabled?.() !== false &&
            running.some((shortcut) => shortcut.description === binding.label && shortcut.keys === keys);
        return runs ? [{ ...binding, keys }] : [];
    });
}

// The shortcuts as the sheet opens, before its own layer pauses the page's, which turning single keys off in it leaves
// listed.
const listed = shallowRef<KeyBinding[]>([]);
watch(
    open,
    (isOpen) => {
        if (isOpen) listed.value = runnable();
    },
    { flush: 'sync', immediate: true },
);
const page = computed(() => pageKeyBindings(listed.value));

// `useSidebarShortcut` registers the sidebar's keys, which a binding here would run twice.
const { hasToggle } = useShellSidebar();
const panel = computed<Listed[]>(() => {
    const own = listed.value.filter((binding) => binding.isPanel);
    if (!hasToggle.value) return own;
    return [...own, { id: 'halogen:sidebar', label: t('layout.sidebar.toggle'), keys: SIDEBAR_KEYS }];
});

const rowKeys = computed<Listed[]>(() => {
    const row = (id: 'previous' | 'next' | 'open' | 'select') => ({
        id,
        label: t(`shortcuts.row.${id}`),
        keys: ROW_KEYS[id],
    });
    const cell = { id: 'cell', label: t('shortcuts.row.cell'), keys: CELL_KEYS };
    const branches = [
        { id: 'expand', label: t('shortcuts.row.expand'), keys: TREE_KEYS.open },
        { id: 'collapse', label: t('shortcuts.row.collapse'), keys: TREE_KEYS.close },
    ];
    return [
        row('previous'),
        row('next'),
        ...(hasLinks.value ? [row('open')] : []),
        row('select'),
        ...(hasCells.value ? [cell] : []),
        ...(hasBranches.value ? branches : []),
    ];
});
const cardKeys = computed<Listed[]>(() =>
    (['previous', 'next', 'left', 'right', 'open', 'select'] as const)
        .filter((id) => id !== 'open' || hasLinks.value)
        .map((id) => ({ id, label: t(`shortcuts.card.${id}`), keys: CARD_KEYS[id] })),
);
</script>

<template>
    <ResponsiveDialog v-model:open="open">
        <ResponsiveDialogContent class="sm:max-w-lg" initial-focus="content">
            <DialogHeader>
                <DialogTitle>{{ t('shortcuts.title') }}</DialogTitle>
            </DialogHeader>
            <ShortcutList :heading="t('shortcuts.panel')" :bindings="panel" />
            <ShortcutList
                v-if="page.length > 0"
                :heading="t('shortcuts.page')"
                :bindings="page"
                :on-row="t(hasCards ? 'shortcuts.on_card' : 'shortcuts.on_row')"
            />
            <p v-else-if="!hasRows && !hasCards" class="text-muted-foreground">{{ t('shortcuts.none') }}</p>
            <ShortcutList v-if="hasRows" :heading="t('shortcuts.rows')" :bindings="rowKeys" />
            <ShortcutList v-if="hasCards" :heading="t('shortcuts.cards')" :bindings="cardKeys" />
            <Field orientation="horizontal">
                <Switch
                    :id="switchId"
                    :checked="singleKeys"
                    :aria-describedby="`${switchId}-description`"
                    @update:checked="writeSingleKeys"
                />
                <FieldContent>
                    <FieldLabel :for="switchId">{{ t('shortcuts.single_key.label') }}</FieldLabel>
                    <FieldDescription :id="`${switchId}-description`">{{
                        t('shortcuts.single_key.description')
                    }}</FieldDescription>
                </FieldContent>
            </Field>
        </ResponsiveDialogContent>
    </ResponsiveDialog>
</template>
