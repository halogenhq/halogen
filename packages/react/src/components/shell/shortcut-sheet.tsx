import { type Translator, type KeyBinding, availableKeys, pageKeyBindings, writeSingleKeys } from '@halogenhq/core';
import { CARD_KEYS, CELL_KEYS, ROW_KEYS, TREE_KEYS } from '@halogenhq/core/rows';
import { shortcuts, useShortcutHint } from '@ui-sdk/react/shortcuts';
import { useId, useState } from 'react';
import { DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { Field, FieldContent, FieldDescription, FieldLabel } from '@/components/ui/field';
import { Kbd } from '@/components/ui/kbd';
import { Switch } from '@/components/ui/switch';
import { useRegisteredKeyBindings, useSingleKeyShortcuts } from '@/hooks/use-key-bindings';
import { useHasNavigation } from '@/hooks/use-row-navigation';
import { SIDEBAR_KEYS, useShellSidebar } from '@/hooks/use-shell-sidebar';
import { useTranslator } from '@/lib/i18n';

// As UI SDK writes the keys for the platform, `⇧⌘P` on a Mac and `Ctrl+Shift+P` elsewhere, with the names that
// `aria-keyshortcuts` gives them for a screen reader.
function Shortcut({ binding }: { binding: string }) {
    const hint = useShortcutHint(binding);
    return (
        <>
            <Kbd aria-hidden="true">{hint.text}</Kbd>
            <span className="sr-only">{hint.ariaKeyshortcuts}</span>
        </>
    );
}

function Shortcuts({ keys }: { keys: string }) {
    return (
        <span className="flex flex-wrap justify-end gap-2">
            {keys.split(' ').map((binding) => (
                <Shortcut key={binding} binding={binding} />
            ))}
        </span>
    );
}

type Listed = Pick<KeyBinding, 'id' | 'label' | 'keys' | 'onRow'>;

// `onRow` says where a record's own shortcut runs.
function ShortcutList({ heading, bindings, onRow }: { heading: string; bindings: Listed[]; onRow?: string }) {
    const id = useId();
    return (
        <section aria-labelledby={id} className="flex flex-col gap-1">
            <h3 id={id} className="text-xs font-medium text-muted-foreground">
                {heading}
            </h3>
            <dl className="flex flex-col">
                {bindings.map((binding) => (
                    <div
                        key={binding.id}
                        className="flex min-h-8 items-center justify-between gap-4 border-b border-border last:border-b-0"
                    >
                        <dt className="flex flex-col">
                            {binding.label}
                            {binding.onRow && <span className="text-xs text-muted-foreground">{onRow}</span>}
                        </dt>
                        <dd>
                            <Shortcuts keys={binding.keys} />
                        </dd>
                    </div>
                ))}
            </dl>
        </section>
    );
}

type RowsHave = { hasLinks: boolean; hasCells: boolean; hasBranches: boolean };

function rowKeys(t: Translator, { hasLinks, hasCells, hasBranches }: RowsHave): Listed[] {
    return [
        { id: 'previous', label: t('shortcuts.row.previous'), keys: ROW_KEYS.previous },
        { id: 'next', label: t('shortcuts.row.next'), keys: ROW_KEYS.next },
        ...(hasLinks ? [{ id: 'open', label: t('shortcuts.row.open'), keys: ROW_KEYS.open }] : []),
        { id: 'select', label: t('shortcuts.row.select'), keys: ROW_KEYS.select },
        ...(hasCells ? [{ id: 'cell', label: t('shortcuts.row.cell'), keys: CELL_KEYS }] : []),
        ...(hasBranches
            ? [
                  { id: 'expand', label: t('shortcuts.row.expand'), keys: TREE_KEYS.open },
                  { id: 'collapse', label: t('shortcuts.row.collapse'), keys: TREE_KEYS.close },
              ]
            : []),
    ];
}

function cardKeys(t: Translator, hasLinks: boolean): Listed[] {
    return [
        { id: 'previous', label: t('shortcuts.card.previous'), keys: CARD_KEYS.previous },
        { id: 'next', label: t('shortcuts.card.next'), keys: CARD_KEYS.next },
        { id: 'left', label: t('shortcuts.card.left'), keys: CARD_KEYS.left },
        { id: 'right', label: t('shortcuts.card.right'), keys: CARD_KEYS.right },
        ...(hasLinks ? [{ id: 'open', label: t('shortcuts.card.open'), keys: CARD_KEYS.open }] : []),
        { id: 'select', label: t('shortcuts.card.select'), keys: CARD_KEYS.select },
    ];
}

// The bindings that UI SDK would run at this moment, with the keys that the single-key setting leaves them.
function runnable(bindings: KeyBinding[]): KeyBinding[] {
    const running = shortcuts.list();
    return bindings.flatMap((binding) => {
        const keys = availableKeys(binding.keys);
        const runs =
            keys !== '' &&
            binding.isEnabled?.() !== false &&
            running.some((shortcut) => shortcut.description === binding.label && shortcut.keys === keys);
        return runs ? [{ ...binding, keys }] : [];
    });
}

// The rows' and the cards' keys run only while one has the focus, so the switch that turns single-key shortcuts off
// (WCAG 2.1.4) leaves them on.
export function ShortcutSheet({ open, onOpenChange }: { open: boolean; onOpenChange: (open: boolean) => void }) {
    const t = useTranslator();
    const bindings = useRegisteredKeyBindings();
    const singleKeys = useSingleKeyShortcuts();
    const switchId = useId();
    const hasRows = useHasNavigation('rows');
    const hasLinks = useHasNavigation('links');
    const hasBranches = useHasNavigation('branches');
    const hasCells = useHasNavigation('cells');
    const hasCards = useHasNavigation('cards');
    // The shortcuts as the sheet opens, before its own layer pauses the page's, which turning single keys off in it
    // leaves listed.
    const [listed, setListed] = useState<KeyBinding[]>([]);
    const [wasOpen, setWasOpen] = useState(false);
    if (open !== wasOpen) {
        setWasOpen(open);
        if (open) setListed(runnable(bindings));
    }
    const page = pageKeyBindings(listed);
    // `useSidebarShortcut` registers the sidebar's keys, which a binding here would run twice.
    const { hasToggle } = useShellSidebar();
    const panel: Listed[] = listed.filter((binding) => binding.isPanel);
    if (hasToggle) panel.push({ id: 'halogen:sidebar', label: t('layout.sidebar.toggle'), keys: SIDEBAR_KEYS });
    return (
        <ResponsiveDialog open={open} onOpenChange={onOpenChange}>
            <ResponsiveDialogContent className="sm:max-w-lg" initialFocus="content">
                <DialogHeader>
                    <DialogTitle>{t('shortcuts.title')}</DialogTitle>
                </DialogHeader>
                <ShortcutList heading={t('shortcuts.panel')} bindings={panel} />
                {page.length > 0 ? (
                    <ShortcutList
                        heading={t('shortcuts.page')}
                        bindings={page}
                        onRow={t(hasCards ? 'shortcuts.on_card' : 'shortcuts.on_row')}
                    />
                ) : (
                    !hasRows && !hasCards && <p className="text-muted-foreground">{t('shortcuts.none')}</p>
                )}
                {hasRows && (
                    <ShortcutList
                        heading={t('shortcuts.rows')}
                        bindings={rowKeys(t, { hasLinks, hasCells, hasBranches })}
                    />
                )}
                {hasCards && <ShortcutList heading={t('shortcuts.cards')} bindings={cardKeys(t, hasLinks)} />}
                <Field orientation="horizontal">
                    <Switch
                        id={switchId}
                        checked={singleKeys}
                        onCheckedChange={writeSingleKeys}
                        aria-describedby={`${switchId}-description`}
                    />
                    <FieldContent>
                        <FieldLabel htmlFor={switchId}>{t('shortcuts.single_key.label')}</FieldLabel>
                        <FieldDescription id={`${switchId}-description`}>
                            {t('shortcuts.single_key.description')}
                        </FieldDescription>
                    </FieldContent>
                </Field>
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    );
}
