import { router, usePage } from '@inertiajs/react';
import { FileTextIcon, HistoryIcon, KeyboardIcon, LayoutGridIcon, PlusIcon, ZapIcon } from 'lucide-react';
import { useMemo, useRef } from 'react';
import { isPanelUrl } from '@/components/actions/action-trigger';
import { AliasedIcon, Icon } from '@/components/icon';
import { Shortcut } from '@/components/shortcut-sheet';
import {
    Command,
    CommandDialog,
    CommandEmpty,
    CommandGroup,
    CommandInput,
    CommandItem,
    CommandList,
    CommandShortcut,
} from '@/components/ui/command';
import { pageKeyBindings, useRegisteredKeyBindings } from '@/hooks/use-key-bindings';
import { recentRecords, recentRecordUrl } from '@/hooks/use-recent-records';
import { useTranslator } from '@/lib/i18n';
import type { Resource } from '@/types';

type Props = {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    /** Opens the sheet of the keyboard shortcuts, once the palette has closed. */
    onShowShortcuts: () => void;
};

/**
 * The command palette that ⌘K or Ctrl+K opens: the records that the user opened last, Create on a list whose policy lets
 * the user create, the page's actions that declare key bindings, and the sidebar's pages, which the server has already
 * left the user's forbidden resources out of. Typing filters them all; searching the records themselves is the global
 * search's.
 */
export function CommandPalette({ open, onOpenChange, onShowShortcuts }: Props) {
    const { props } = usePage<{ canCreate?: boolean; resource?: Resource }>();
    const { panel, auth } = props;
    const t = useTranslator();
    const bindings = useRegisteredKeyBindings();
    const actions = pageKeyBindings(bindings).filter((binding) => !binding.row);
    // The records as they were when the palette opened.
    const recent = useMemo(
        () => (open ? recentRecords(auth.user ? String(auth.user.id) : undefined) : []),
        [open, auth.user],
    );
    // What to run once the palette has closed and returned the focus, such as an action whose modal takes it next.
    const pending = useRef<(() => void) | null>(null);
    const select = (run: () => void) => {
        pending.current = run;
        onOpenChange(false);
    };
    const visit = (url: string, newTab = false) =>
        select(() => {
            if (newTab) window.open(url, '_blank', 'noopener,noreferrer');
            else if (isPanelUrl(url, panel.path)) router.visit(url);
            else window.location.assign(url);
        });

    return (
        <CommandDialog
            open={open}
            onOpenChange={onOpenChange}
            onOpenChangeComplete={(isOpen) => {
                if (isOpen) return;
                const run = pending.current;
                pending.current = null;
                run?.();
            }}
            title={t('command_palette.title')}
            description={t('command_palette.description')}
            className="sm:max-w-lg"
        >
            <Command>
                <CommandInput placeholder={t('command_palette.placeholder')} />
                <CommandList>
                    <CommandEmpty>{t('command_palette.empty')}</CommandEmpty>
                    {recent.length > 0 && (
                        <CommandGroup heading={t('command_palette.recent')}>
                            {recent.map((record) => (
                                <CommandItem
                                    key={`${record.slug}/${record.key}`}
                                    value={`recent:${record.slug}/${record.key}`}
                                    keywords={[record.title, record.label]}
                                    onSelect={() => visit(recentRecordUrl(panel.path, record))}
                                >
                                    <HistoryIcon />
                                    <span className="truncate">{record.title}</span>
                                    <CommandShortcut>{record.label}</CommandShortcut>
                                </CommandItem>
                            ))}
                        </CommandGroup>
                    )}
                    {((props.canCreate && props.resource) || actions.length > 0) && (
                        <CommandGroup heading={t('command_palette.actions')}>
                            {props.canCreate && props.resource && (
                                <CommandItem
                                    value="create"
                                    keywords={[t('command_palette.create', { label: props.resource.modelLabel })]}
                                    onSelect={() => visit(`${panel.path}/${props.resource?.slug}/create`)}
                                >
                                    <PlusIcon />
                                    {t('command_palette.create', { label: props.resource.modelLabel })}
                                </CommandItem>
                            )}
                            {actions.map((action) => (
                                <CommandItem
                                    key={action.id}
                                    value={`action:${action.id}`}
                                    keywords={[action.label]}
                                    disabled={!(action.isEnabled?.() ?? true)}
                                    onSelect={() => select(action.run)}
                                >
                                    <ZapIcon />
                                    {action.label}
                                    <CommandShortcut>
                                        <Shortcut binding={action.keys[0]} />
                                    </CommandShortcut>
                                </CommandItem>
                            ))}
                        </CommandGroup>
                    )}
                    <CommandGroup heading={t('command_palette.navigation')}>
                        <CommandItem
                            value={`page:${panel.path}`}
                            keywords={[t('pages.dashboard.title')]}
                            onSelect={() => visit(panel.path)}
                        >
                            <AliasedIcon alias="dashboardNavigationItem" fallback={LayoutGridIcon} />
                            {t('pages.dashboard.title')}
                        </CommandItem>
                        {panel.navigation.flatMap((group) =>
                            group.items.map((item) => (
                                <CommandItem
                                    key={item.url}
                                    value={`page:${item.url}`}
                                    keywords={[item.label, ...(group.label ? [group.label] : [])]}
                                    onSelect={() => visit(item.url, item.shouldOpenUrlInNewTab)}
                                >
                                    {item.icon ? <Icon name={item.icon} /> : <FileTextIcon />}
                                    <span className="truncate">{item.label}</span>
                                    {group.label && <CommandShortcut>{group.label}</CommandShortcut>}
                                </CommandItem>
                            )),
                        )}
                    </CommandGroup>
                    <CommandGroup heading={t('command_palette.help')}>
                        <CommandItem
                            value="shortcuts"
                            keywords={[t('shortcuts.title')]}
                            onSelect={() => select(onShowShortcuts)}
                        >
                            <KeyboardIcon />
                            {t('shortcuts.title')}
                            <CommandShortcut>
                                <Shortcut binding="shift+/" />
                            </CommandShortcut>
                        </CommandItem>
                    </CommandGroup>
                </CommandList>
            </Command>
        </CommandDialog>
    );
}
