import { useId } from 'react';
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Field, FieldContent, FieldDescription, FieldLabel } from '@/components/ui/field';
import { Kbd, KbdGroup } from '@/components/ui/kbd';
import { Switch } from '@/components/ui/switch';
import {
    keyParts,
    pageKeyBindings,
    useRegisteredKeyBindings,
    useSingleKeyShortcuts,
    type RegisteredKeyBinding,
} from '@/hooks/use-key-bindings';
import { useTranslator, type Translator } from '@/lib/i18n';

/** Whether the device is an Apple one, whose ⌘ key `mod` means, as tinykeys decides it. */
const isApple = typeof navigator === 'object' && /Mac|iPod|iPhone|iPad/.test(navigator.platform);

/** The keys of a binding as the keyboard labels them: `⌘ ⇧ P` on a Mac, `Ctrl Shift P` elsewhere. */
function keyLabels(binding: string, t: Translator) {
    const { modifiers, key } = keyParts(binding);
    if (key === '/' && modifiers.has('shift') && !modifiers.has('alt')) {
        return [...(modifiers.has('mod') ? [isApple ? '⌘' : t('shortcuts.keys.ctrl')] : []), '?'];
    }
    const held = [
        modifiers.has('mod') && (isApple ? '⌘' : t('shortcuts.keys.ctrl')),
        modifiers.has('alt') && (isApple ? '⌥' : t('shortcuts.keys.alt')),
        modifiers.has('shift') && (isApple ? '⇧' : t('shortcuts.keys.shift')),
    ].filter((label): label is string => !!label);
    const named: Record<string, string> = {
        enter: isApple ? '↵' : t('shortcuts.keys.enter'),
        backspace: isApple ? '⌫' : t('shortcuts.keys.backspace'),
        del: isApple ? '⌦' : t('shortcuts.keys.delete'),
    };
    return [...held, named[key] ?? key.toUpperCase()];
}

/** A binding's keys, each in a `Kbd`. */
export function Shortcut({ binding }: { binding: string }) {
    const t = useTranslator();
    return (
        <KbdGroup>
            {keyLabels(binding, t).map((label, index) => (
                <Kbd key={index}>{label}</Kbd>
            ))}
        </KbdGroup>
    );
}

/** A binding's keys, each binding of an action that has several apart. */
function Shortcuts({ keys }: { keys: string[] }) {
    return (
        <span className="flex flex-wrap justify-end gap-2">
            {keys.map((binding) => (
                <Shortcut key={binding} binding={binding} />
            ))}
        </span>
    );
}

/** A section of the sheet: its heading and its shortcuts, each beside its keys. */
function ShortcutList({ heading, bindings }: { heading: string; bindings: RegisteredKeyBinding[] }) {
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

/**
 * The sheet that `?` opens: the panel's shortcuts, the page's, those of a table's rows marked as running on the
 * focused row, and the switch that turns single-key shortcuts off (WCAG 2.1.4).
 */
export function ShortcutSheet({ open, onOpenChange }: { open: boolean; onOpenChange: (open: boolean) => void }) {
    const t = useTranslator();
    const bindings = useRegisteredKeyBindings();
    const [singleKeys, setSingleKeys] = useSingleKeyShortcuts();
    const switchId = useId();
    const page = pageKeyBindings(bindings);
    return (
        <Dialog open={open} onOpenChange={onOpenChange}>
            <DialogContent className="sm:max-w-lg">
                <DialogHeader>
                    <DialogTitle>{t('shortcuts.title')}</DialogTitle>
                    <DialogDescription>{t('shortcuts.description')}</DialogDescription>
                </DialogHeader>
                <ShortcutList heading={t('shortcuts.panel')} bindings={bindings.filter((binding) => binding.isPanel)} />
                {page.length > 0 ? (
                    <ShortcutList heading={t('shortcuts.page')} bindings={page} />
                ) : (
                    <p className="text-muted-foreground">{t('shortcuts.none')}</p>
                )}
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
            </DialogContent>
        </Dialog>
    );
}
