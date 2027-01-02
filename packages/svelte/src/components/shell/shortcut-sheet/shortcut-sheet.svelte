<script lang="ts">
    import { pageKeyBindings, type KeyBinding, writeSingleKeys } from '@halogenhq/core';
    import { untrack } from 'svelte';
    import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
    import { DialogHeader, DialogTitle } from '@/components/ui/dialog';
    import { Field, FieldContent, FieldDescription, FieldLabel } from '@/components/ui/field';
    import { Switch } from '@/components/ui/switch';
    import { useTranslator } from '@/lib/i18n';
    import { useRegisteredKeyBindings, useSingleKeyShortcuts } from '@/lib/use-key-bindings.svelte';
    import { useHasNavigation } from '@/lib/use-row-navigation.svelte';
    import { SIDEBAR_KEYS, useShellSidebar } from '@/lib/use-shell-sidebar.svelte';
    import { cardKeys, rowKeys, runnable, type Listed } from './listed';
    import ShortcutList from './shortcut-list.svelte';

    // The rows' and the cards' keys run only while one has the focus, so the switch that turns single-key shortcuts off
    // (WCAG 2.1.4) leaves them on.
    let { open = $bindable() }: { open: boolean } = $props();
    const t = useTranslator();
    const id = $props.id();
    const bindings = useRegisteredKeyBindings();
    const singleKeys = useSingleKeyShortcuts();
    const hasRows = useHasNavigation('rows');
    const hasLinks = useHasNavigation('links');
    const hasBranches = useHasNavigation('branches');
    const hasCells = useHasNavigation('cells');
    const hasCards = useHasNavigation('cards');
    const shell = useShellSidebar();

    // The shortcuts as the sheet opens, before its own layer pauses the page's, which turning single keys off in it
    // leaves listed.
    let kept: KeyBinding[] = [];
    const listed = $derived.by(() => {
        if (open) kept = untrack(() => runnable(bindings.current));
        return kept;
    });
    const page = $derived(pageKeyBindings(listed));
    // `useSidebarShortcut` registers the sidebar's keys, which a binding here would run twice.
    const sidebar = $derived({ id: 'halogen:sidebar', label: t('layout.sidebar.toggle'), keys: SIDEBAR_KEYS });
    const panel = $derived<Listed[]>([
        ...listed.filter((binding) => binding.isPanel),
        ...(shell.hasToggle ? [sidebar] : []),
    ]);
</script>

<ResponsiveDialog bind:open>
    <ResponsiveDialogContent class="sm:max-w-lg" initialFocus="content">
        <DialogHeader><DialogTitle>{t('shortcuts.title')}</DialogTitle></DialogHeader>
        <ShortcutList heading={t('shortcuts.panel')} bindings={panel} />
        {#if page.length > 0}
            <ShortcutList
                heading={t('shortcuts.page')}
                bindings={page}
                onRow={t(hasCards.current ? 'shortcuts.on_card' : 'shortcuts.on_row')}
            />
        {:else if !hasRows.current && !hasCards.current}
            <p class="text-muted-foreground">{t('shortcuts.none')}</p>
        {/if}
        {#if hasRows.current}
            <ShortcutList
                heading={t('shortcuts.rows')}
                bindings={rowKeys(t, {
                    hasLinks: hasLinks.current,
                    hasCells: hasCells.current,
                    hasBranches: hasBranches.current,
                })}
            />
        {/if}
        {#if hasCards.current}
            <ShortcutList heading={t('shortcuts.cards')} bindings={cardKeys(t, hasLinks.current)} />
        {/if}
        <Field orientation="horizontal">
            <Switch
                {id}
                bind:checked={() => singleKeys.current, writeSingleKeys}
                aria-describedby={`${id}-description`}
            />
            <FieldContent>
                <FieldLabel for={id}>{t('shortcuts.single_key.label')}</FieldLabel>
                <FieldDescription id={`${id}-description`}>{t('shortcuts.single_key.description')}</FieldDescription>
            </FieldContent>
        </Field>
    </ResponsiveDialogContent>
</ResponsiveDialog>
