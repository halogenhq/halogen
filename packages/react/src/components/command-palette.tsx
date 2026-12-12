import { storageOwnerKey, type Translator } from '@halogenhq/core';
import { RECORD_MODAL_VISIT, recordModalUrl } from '@halogenhq/core/record-modal';
import { router, usePage } from '@inertiajs/react';
import { CommandStatus, type ListFilter } from '@ui-sdk/react/command';
import { fuzzyScore } from '@ui-sdk/react/text-match';
import { FileTextIcon, HistoryIcon, KeyboardIcon, LayoutGridIcon, PlusIcon, ZapIcon } from 'lucide-react';
import { useMemo, useRef } from 'react';
import { isPanelUrl } from '@/components/actions/action-trigger';
import { GlobalSearchResults, RECORD_VALUE } from '@/components/global-search-results';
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
import { useGlobalSearch, type GlobalSearchState } from '@/hooks/use-global-search';
import { availableKeys, pageKeyBindings, useRegisteredKeyBindings } from '@/hooks/use-key-bindings';
import { recentRecords, recentRecordUrl } from '@/hooks/use-recent-records';
import { useListAnnouncement } from '@/hooks/use-list-announcement';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

type Props = {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    /** Opens the sheet of the keyboard shortcuts, once the palette has closed. */
    onShowShortcuts: () => void;
};

/** A command's label, which takes the row's room and is cut short before the detail's column. */
function Title({ children }: { children: string }) {
    return <span className="min-w-0 flex-1 truncate">{children}</span>;
}

/**
 * Text at the end of a command, such as a record's model label, which the search doesn't match: a column of its own at
 * the row's end, so that the details of the rows line up whatever their labels' lengths.
 */
function Detail({ children }: { children: string }) {
    return <span className="w-1/3 shrink-0 truncate text-end text-xs text-muted-foreground">{children}</span>;
}

/**
 * Keeps the global search's records, which the server already matched and ordered, and filters the other commands by
 * their labels and keywords with UI SDK's fuzzy score, a keyword counting a little less than the label.
 */
const filter: ListFilter<string> = (item, query) =>
    item.value.startsWith(RECORD_VALUE) ||
    Math.max(fuzzyScore(item.label, query), ...(item.keywords ?? []).map((word) => fuzzyScore(word, query) * 0.9));

/** What the records' status says: their count, or why there are none to show. */
function searchStatus(t: Translator, state: GlobalSearchState, count: number, others: number): string {
    switch (state) {
        case 'loading':
            return t('global_search.searching');
        case 'throttled':
            return t('global_search.throttled');
        case 'failed':
            return t('global_search.failed');
        case 'found':
            // With no command at all, the list's empty state speaks instead.
            if (count > 0) return t('controls.results', { count });
            return others > 0 ? t('global_search.empty') : '';
        case 'idle':
            return '';
    }
}

/** The path of `url`, a URL of the panel or a path, without its query string. */
const pathOf = (url: string) => new URL(url, 'http://localhost').pathname;

/**
 * The command palette that the panel's key bindings, ⌘K or Ctrl+K unless set, and the top bar's search field open, on
 * UI SDK's Command: the records that the user opened last, Create for each resource whose policy lets the user create,
 * from any page, the page's actions that declare key bindings, and the sidebar's pages, which the server has already left the user's
 * forbidden resources out of. Typing filters them by their labels and keywords with UI SDK's fuzzy score, and, in a
 * panel with a global search, searches the records too, whose groups follow the pages in the server's order (see
 * `useGlobalSearch`). The search's status line says that it's searching, that it was throttled or failed, that no
 * record matches, or how many did, which screen readers hear. An action's keys run it from the palette too, and its
 * item names them for screen readers through `aria-keyshortcuts`.
 */
export function CommandPalette({ open, onOpenChange, onShowShortcuts }: Props) {
    const { props, url } = usePage();
    const { panel, auth } = props;
    const t = useTranslator();
    const announcement = useListAnnouncement();
    const search = useGlobalSearch();
    const bindings = useRegisteredKeyBindings();
    const actions = pageKeyBindings(bindings).filter((binding) => !binding.row);
    // The records as they were when the palette opened.
    const recent = useMemo(() => (open ? recentRecords(storageOwnerKey({ auth, panel })) : []), [open, auth, panel]);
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
    // A simple resource's list opens its create modal over itself, keeping its query, rather than loading again.
    const create = (target: string) =>
        pathOf(target) === pathOf(url) && new URL(target, 'http://localhost').searchParams.has('create')
            ? select(() => router.visit(recordModalUrl(url, null), RECORD_MODAL_VISIT))
            : visit(target);
    const creatable = panel.creatableResources ?? [];
    // The records' commands, each result's and its actions', which the status leaves out of the other commands' count.
    const recordCommands = search.groups.reduce(
        (count, group) =>
            count + group.results.reduce((commands, result) => commands + 1 + (result.actions?.length ?? 0), 0),
        0,
    );

    return (
        <CommandDialog
            open={open}
            onOpenChange={onOpenChange}
            onOpenChangeComplete={(isOpen) => {
                if (isOpen) return;
                // The palette opens again on an empty field, so it forgets the last search's records.
                search.setQuery('');
                const run = pending.current;
                pending.current = null;
                run?.();
            }}
            title={t('command_palette.title')}
            description={t('command_palette.description')}
            className="sm:max-w-lg"
        >
            <Command filter={filter} status={search.status} announcement={announcement} onQueryChange={search.setQuery}>
                <CommandInput placeholder={t('command_palette.placeholder')} />
                {search.isEnabled && (
                    <CommandStatus
                        className={cn(
                            'px-3 pt-2 text-xs text-muted-foreground empty:hidden',
                            search.state === 'found' && search.count > 0 && 'sr-only',
                        )}
                    >
                        {(state) => searchStatus(t, search.state, search.count, state.count - recordCommands)}
                    </CommandStatus>
                )}
                <CommandEmpty>
                    {(state) => (state.empty && !state.loading ? t('command_palette.empty') : null)}
                </CommandEmpty>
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
                                    <Title>{record.title}</Title>
                                    <Detail>{record.label}</Detail>
                                </CommandItem>
                            ))}
                        </CommandGroup>
                    )}
                    {(creatable.length > 0 || actions.length > 0) && (
                        <CommandGroup heading={t('command_palette.actions')}>
                            {creatable.map((resource) => {
                                const label = t('command_palette.create', { label: resource.modelLabel });
                                return (
                                    <CommandItem
                                        key={resource.url}
                                        value={`create:${resource.url}`}
                                        label={label}
                                        onSelect={() => create(resource.url)}
                                    >
                                        <PlusIcon />
                                        <Title>{label}</Title>
                                    </CommandItem>
                                );
                            })}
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
                                        <Title>{action.label}</Title>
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
                                <Title>{t('pages.dashboard.title')}</Title>
                            </CommandItem>
                        )}
                        {(panel.navigation ?? []).flatMap((group) =>
                            group.items.map((item) => (
                                <CommandItem
                                    key={item.url}
                                    value={`page:${item.url}`}
                                    label={item.label}
                                    keywords={group.label ? [group.label] : undefined}
                                    onSelect={() => visit(item.url, item.shouldOpenUrlInNewTab)}
                                >
                                    {item.icon ? <Icon name={item.icon} /> : <FileTextIcon />}
                                    <Title>{item.label}</Title>
                                    {group.label && <Detail>{group.label}</Detail>}
                                </CommandItem>
                            )),
                        )}
                    </CommandGroup>
                    <GlobalSearchResults groups={search.groups} visit={visit} />
                    <CommandGroup heading={t('command_palette.help')}>
                        <CommandItem
                            value="shortcuts"
                            label={t('shortcuts.title')}
                            shortcut="?"
                            onSelect={() => select(onShowShortcuts)}
                        >
                            <KeyboardIcon />
                            <Title>{t('shortcuts.title')}</Title>
                            <CommandShortcut />
                        </CommandItem>
                    </CommandGroup>
                </CommandList>
            </Command>
        </CommandDialog>
    );
}
