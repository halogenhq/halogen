import type { Resource } from '@halogenhq/core';
import { RECORD_MODAL_VISIT, recordModalUrl } from '@halogenhq/core/record-modal';
import { router, usePage } from '@inertiajs/react';
import { FileTextIcon, HistoryIcon, KeyboardIcon, LayoutGridIcon, PlusIcon, ZapIcon } from 'lucide-react';
import { useMemo, useRef } from 'react';
import { isPanelUrl } from '@/components/actions/action-trigger';
import { AliasedIcon, Icon } from '@/components/icon';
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
import { availableKeys, pageKeyBindings, useRegisteredKeyBindings } from '@/hooks/use-key-bindings';
import { recentRecords, recentRecordUrl } from '@/hooks/use-recent-records';
import { useTranslator } from '@/lib/i18n';

type Props = {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    /** Opens the sheet of the keyboard shortcuts, once the palette has closed. */
    onShowShortcuts: () => void;
};

/** Text at the end of a command, such as a record's model label, which the search doesn't match. */
function Detail({ children }: { children: string }) {
    return <span className="ms-auto truncate text-xs text-muted-foreground">{children}</span>;
}

/**
 * The command palette that ⌘K or Ctrl+K opens, on UI SDK's Command: the records that the user opened last, Create on a
 * list whose policy lets the user create, the page's actions that declare key bindings, and the sidebar's pages, which
 * the server has already left the user's forbidden resources out of. Typing filters them all by their labels and
 * keywords with UI SDK's fuzzy filter; searching the records themselves is the global search's. An action's keys run it
 * from the palette too, and its item names them for screen readers through `aria-keyshortcuts`.
 */
export function CommandPalette({ open, onOpenChange, onShowShortcuts }: Props) {
    const { props, url } = usePage<{ canCreate?: boolean; resource?: Resource; simple?: boolean }>();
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
    const create =
        props.canCreate && props.resource && t('command_palette.create', { label: props.resource.modelLabel });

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
                <CommandEmpty>{t('command_palette.empty')}</CommandEmpty>
                <CommandList>
                    {recent.length > 0 && (
                        <CommandGroup heading={t('command_palette.recent')}>
                            {recent.map((record) => (
                                <CommandItem
                                    key={`${record.slug}/${record.key}`}
                                    value={`recent:${record.slug}/${record.key}`}
                                    label={record.title}
                                    keywords={[record.label]}
                                    onSelect={() => visit(recentRecordUrl(panel.path, record))}
                                >
                                    <HistoryIcon />
                                    <span className="truncate">{record.title}</span>
                                    <Detail>{record.label}</Detail>
                                </CommandItem>
                            ))}
                        </CommandGroup>
                    )}
                    {(create || actions.length > 0) && (
                        <CommandGroup heading={t('command_palette.actions')}>
                            {create && (
                                <CommandItem
                                    value="create"
                                    label={create}
                                    onSelect={() =>
                                        props.simple
                                            ? select(() => router.visit(recordModalUrl(url, null), RECORD_MODAL_VISIT))
                                            : visit(`${panel.path}/${props.resource?.slug}/create`)
                                    }
                                >
                                    <PlusIcon />
                                    {create}
                                </CommandItem>
                            )}
                            {actions.map((action) => {
                                const keys = availableKeys(action.keys);
                                return (
                                    <CommandItem
                                        key={action.id}
                                        value={`action:${action.id}`}
                                        label={action.label}
                                        shortcut={keys || undefined}
                                        disabled={!(action.isEnabled?.() ?? true)}
                                        onSelect={() => select(action.run)}
                                    >
                                        <ZapIcon />
                                        {action.label}
                                        {keys && <CommandShortcut />}
                                    </CommandItem>
                                );
                            })}
                        </CommandGroup>
                    )}
                    <CommandGroup heading={t('command_palette.navigation')}>
                        {!panel.homeUrl && (
                            <CommandItem
                                value={`page:${panel.path}`}
                                label={t('pages.dashboard.title')}
                                onSelect={() => visit(panel.path)}
                            >
                                <AliasedIcon alias="dashboardNavigationItem" fallback={LayoutGridIcon} />
                                {t('pages.dashboard.title')}
                            </CommandItem>
                        )}
                        {panel.navigation.flatMap((group) =>
                            group.items.map((item) => (
                                <CommandItem
                                    key={item.url}
                                    value={`page:${item.url}`}
                                    label={item.label}
                                    keywords={group.label ? [group.label] : undefined}
                                    onSelect={() => visit(item.url, item.shouldOpenUrlInNewTab)}
                                >
                                    {item.icon ? <Icon name={item.icon} /> : <FileTextIcon />}
                                    <span className="truncate">{item.label}</span>
                                    {group.label && <Detail>{group.label}</Detail>}
                                </CommandItem>
                            )),
                        )}
                    </CommandGroup>
                    <CommandGroup heading={t('command_palette.help')}>
                        <CommandItem
                            value="shortcuts"
                            label={t('shortcuts.title')}
                            shortcut="?"
                            onSelect={() => select(onShowShortcuts)}
                        >
                            <KeyboardIcon />
                            {t('shortcuts.title')}
                            <CommandShortcut />
                        </CommandItem>
                    </CommandGroup>
                </CommandList>
            </Command>
        </CommandDialog>
    );
}
