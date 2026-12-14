import type { Translator } from '@halogenhq/core';
import { ROW_KEYS } from '@halogenhq/core/rows';
import { shortcuts, useShortcutHint } from '@ui-sdk/react/shortcuts';
import { useId, useMemo } from 'react';
import { DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { Field, FieldContent, FieldDescription, FieldLabel } from '@/components/ui/field';
import { Kbd } from '@/components/ui/kbd';
import { Switch } from '@/components/ui/switch';
import {
    availableKeys,
    pageKeyBindings,
    useRegisteredKeyBindings,
    useSingleKeyShortcuts,
    type RegisteredKeyBinding,
} from '@/hooks/use-key-bindings';
import { useHasRowNavigation } from '@/hooks/use-row-navigation';
import { useTranslator } from '@/lib/i18n';

/**
 * One binding's keys as UI SDK writes them for the platform, `⇧⌘P` on a Mac and `Ctrl+Shift+P` elsewhere, with the
 * names that `aria-keyshortcuts` gives them for a screen reader.
 */
function Shortcut({ binding }: { binding: string }) {
    const hint = useShortcutHint(binding);
    return (
        <>
            <Kbd aria-hidden="true">{hint.text}</Kbd>
            <span className="sr-only">{hint.ariaKeyshortcuts}</span>
        </>
    );
}

/** The keys of a shortcut, each of its bindings apart. */
function Shortcuts({ keys }: { keys: string }) {
    return (
        <span className="flex flex-wrap justify-end gap-2">
            {keys.split(' ').map((binding) => (
                <Shortcut key={binding} binding={binding} />
            ))}
        </span>
    );
}

/** A shortcut as the sheet lists it: what it does, its keys, and the row it runs on, if any. */
type Listed = Pick<RegisteredKeyBinding, 'id' | 'label' | 'keys'> & { row?: Element | null };

/** A section of the sheet: its heading and its shortcuts, each beside its keys. */
function ShortcutList({ heading, bindings }: { heading: string; bindings: Listed[] }) {
    const t = useTranslator();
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
                        className="flex min-h-(--control-h) items-center justify-between gap-4 border-b border-border last:border-b-0"
                    >
                        <dt className="flex flex-col">
                            {binding.label}
                            {binding.row && (
                                <span className="text-xs text-muted-foreground">{t('shortcuts.on_row')}</span>
                            )}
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

/** The keys that move along a table's rows, open a row's record and select the row. */
function rowKeys(t: Translator): Listed[] {
    return [
        { id: 'previous', label: t('shortcuts.row.previous'), keys: ROW_KEYS.previous },
        { id: 'next', label: t('shortcuts.row.next'), keys: ROW_KEYS.next },
        { id: 'open', label: t('shortcuts.row.open'), keys: ROW_KEYS.open },
        { id: 'select', label: t('shortcuts.row.select'), keys: ROW_KEYS.select },
    ];
}

/**
 * The sheet that `?` opens: the shortcuts that can run as it opens, which UI SDK's `shortcuts.list()` names, the
 * panel's apart from the page's and those of the focused table row marked so, the keys that move along a table's rows
 * when the page shows one, and the switch that turns single-key shortcuts off (WCAG 2.1.4). The rows' keys run only
 * while a row has the focus, so the switch leaves them on.
 */
export function ShortcutSheet({ open, onOpenChange }: { open: boolean; onOpenChange: (open: boolean) => void }) {
    const t = useTranslator();
    const bindings = useRegisteredKeyBindings();
    const [singleKeys, setSingleKeys] = useSingleKeyShortcuts();
    const switchId = useId();
    const hasRows = useHasRowNavigation();
    // The shortcuts as the sheet opens, before its own layer pauses the page's, which turning single keys off in it
    // leaves listed.
    const listed = useMemo(() => {
        if (!open) return [];
        const runnable = shortcuts.list();
        return bindings.flatMap((binding) => {
            const keys = availableKeys(binding.keys);
            const runs = runnable.some(
                (shortcut) =>
                    shortcut.description === binding.label &&
                    shortcut.keys === keys &&
                    !!shortcut.scope === !!binding.row,
            );
            return runs ? [{ ...binding, keys }] : [];
        });
    }, [open]);
    const page = pageKeyBindings(listed);
    return (
        <ResponsiveDialog open={open} onOpenChange={onOpenChange}>
            <ResponsiveDialogContent className="sm:max-w-lg" initialFocus="content">
                <DialogHeader>
                    <DialogTitle>{t('shortcuts.title')}</DialogTitle>
                    <DialogDescription>{t('shortcuts.description')}</DialogDescription>
                </DialogHeader>
                <ShortcutList heading={t('shortcuts.panel')} bindings={listed.filter((binding) => binding.isPanel)} />
                {page.length > 0 ? (
                    <ShortcutList heading={t('shortcuts.page')} bindings={page} />
                ) : (
                    <p className="text-muted-foreground">{t('shortcuts.none')}</p>
                )}
                {hasRows && <ShortcutList heading={t('shortcuts.rows')} bindings={rowKeys(t)} />}
                <Field orientation="horizontal">
                    <Switch
                        id={switchId}
                        checked={singleKeys}
                        onCheckedChange={setSingleKeys}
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
