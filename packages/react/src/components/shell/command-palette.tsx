import {
    rememberedUrl,
    startsWords,
    storageOwnerKey,
    trim,
    type NavigationItem,
    type Translator,
    isPanelUrl,
} from '@halogenhq/core';
import { RECORD_MODAL_VISIT, recordModalUrl } from '@halogenhq/core/record-modal';
import { router, usePage } from '@inertiajs/react';
import { CommandInput, CommandStatus, type ListFilter } from '@ui-sdk/react/command';
import { fuzzyScore } from '@ui-sdk/react/text-match';
import {
    ArrowDownIcon,
    ArrowUpIcon,
    CornerDownLeftIcon,
    FileTextIcon,
    HistoryIcon,
    KeyboardIcon,
    LayoutGridIcon,
    MessageSquareTextIcon,
    PlusIcon,
    SearchIcon,
    XIcon,
    ZapIcon,
} from 'lucide-react';
import { useMemo, useRef, useState } from 'react';
import { reachAssistant } from '@/components/assistant/assistant-button';
import { GlobalSearchResults, RECORD_VALUE } from '@/components/global-search-results';
import { AliasedIcon, Icon } from '@/components/icon';
import { useMenuCommands } from '@/components/shell/menu-commands';
import { Button } from '@/components/patterns/button';
import {
    Command,
    CommandDialog,
    CommandEmpty,
    CommandGroup,
    CommandItem,
    CommandList,
    CommandShortcut,
} from '@/components/ui/command';
import { DialogClose } from '@/components/ui/dialog';
import { InputGroup, InputGroupAddon } from '@/components/ui/input-group';
import { Kbd, KbdGroup } from '@/components/ui/kbd';
import { useGlobalSearch, type GlobalSearchState } from '@/hooks/use-global-search';
import { availableKeys, pageKeyBindings, useRegisteredKeyBindings } from '@/hooks/use-key-bindings';
import { recentRecords, recentRecordUrl } from '@/hooks/use-recent-records';
import { useListAnnouncement } from '@/hooks/use-list-announcement';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { useAuth, usePanel } from '@/lib/panel-context';

type Props = {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    // Runs once the palette has closed.
    onShowShortcuts: () => void;
};

function Title({ children }: { children: string }) {
    return <span className="min-w-0 flex-1 truncate">{children}</span>;
}

// A column of its own at the row's end, so that the details of the rows line up whatever their labels' lengths.
function Detail({ children }: { children: string }) {
    return <span className="w-1/3 shrink-0 truncate text-end text-xs text-muted-foreground">{children}</span>;
}

// The server already matched and ordered the global search's records. The panel's own commands match by the starts of
// their words, which letters scattered across a label don't, and a keyword counts a little less than the label.
const wordScore = (text: string, query: string) =>
    startsWords(text, query) ? Math.max(fuzzyScore(text, query), 0.01) : 0;
const filter: ListFilter<string> = (item, query) =>
    item.value.startsWith(RECORD_VALUE) ||
    Math.max(wordScore(item.label, query), ...(item.keywords ?? []).map((word) => wordScore(word, query) * 0.9));

function searchStatus(t: Translator, state: GlobalSearchState, count: number, others: number): string {
    switch (state) {
        case 'loading':
            return t('global_search.searching');
        case 'throttled':
            return t('global_search.throttled');
        case 'failed':
            return t('global_search.failed');
        case 'found':
            // Heard alone, since the list shows them. With no command at all, its empty state speaks instead.
            return count + others > 0 ? t('controls.results', { count: count || others }) : '';
        case 'idle':
            return '';
    }
}

const pathnameOf = (url: string) => new URL(url, 'http://localhost').pathname;

// The sidebar's pages arrive without the user's forbidden resources, which the server already left out.
export function CommandPalette({ open, onOpenChange, onShowShortcuts }: Props) {
    const { url } = usePage();
    const panel = usePanel();
    const auth = useAuth();
    const t = useTranslator();
    const announcement = useListAnnouncement();
    const search = useGlobalSearch();
    const bindings = useRegisteredKeyBindings();
    const actions = pageKeyBindings(bindings.filter((binding) => !binding.onRow));
    // The records as they were when the palette opened.
    const recent = useMemo(() => (open ? recentRecords(storageOwnerKey({ auth, panel })) : []), [open, auth, panel]);
    // What to run once the palette has closed and returned the focus, such as an action whose modal takes it next.
    const pending = useRef<(() => void) | null>(null);
    const select = (run: () => void) => {
        pending.current = run;
        onOpenChange(false);
    };
    const go = (url: string, newTab = false) => {
        if (newTab) window.open(url, '_blank', 'noopener,noreferrer');
        else if (isPanelUrl(url, panel.path)) router.visit(rememberedUrl({ auth, panel }, url));
        else window.location.assign(url);
    };
    const visit = (url: string, newTab?: boolean) => select(() => go(url, newTab));
    // A simple resource's list opens its create modal over itself, keeping its query, rather than loading again.
    const create = (target: string) =>
        pathnameOf(target) === pathnameOf(url) && new URL(target, 'http://localhost').searchParams.has('create')
            ? select(() => router.visit(recordModalUrl(url, null), RECORD_MODAL_VISIT))
            : visit(target);
    const navigationItem = (item: NavigationItem, place: string | undefined) => (
        <CommandItem
            key={item.url}
            value={`page:${item.url}`}
            label={item.label}
            keywords={place ? [place] : undefined}
            onSelect={() => visit(item.url, item.openUrlInNewTab)}
        >
            {item.icon ? <Icon name={item.icon} /> : <FileTextIcon />}
            <Title>{item.label}</Title>
            {place && <Detail>{place}</Detail>}
        </CommandItem>
    );
    const [isSearching, setSearching] = useState(false);
    const menus = useMenuCommands(isSearching, go);
    const creatable = panel.creatableResources ?? [];
    // The records' commands, each result's and its actions', which the status leaves out of the other commands' count.
    const recordCommands = search.groups.reduce(
        (count, group) =>
            count + group.results.reduce((commands, result) => commands + 1 + (result.actions?.length ?? 0), 0),
        0,
    );

    return (
        <>
            <CommandDialog
                open={open}
                onOpenChange={onOpenChange}
                onOpenChangeComplete={(isOpen) => {
                    if (isOpen) return;
                    // The palette opens again on an empty field, so it forgets the last search's records.
                    search.setQuery('');
                    setSearching(false);
                    const run = pending.current;
                    pending.current = null;
                    run?.();
                }}
                title={t('command_palette.title')}
                description={t('command_palette.description')}
                className="command-menu max-sm:top-0 max-sm:max-w-none max-sm:rounded-t-none! sm:max-h-[calc(100dvh*2/3-1rem)] sm:max-w-lg sm:grid-rows-[minmax(0,1fr)]"
            >
                <Command
                    filter={filter}
                    status={search.status}
                    announcement={announcement}
                    onQueryChange={(query, details) => {
                        setSearching(trim(query) !== '');
                        search.setQuery(query, details);
                    }}
                >
                    <SearchInput placeholder={t('command_palette.placeholder')} />
                    {search.isEnabled && (
                        <CommandStatus
                            className={cn(
                                'px-3 pt-2 text-xs text-muted-foreground empty:hidden',
                                search.state === 'found' && 'sr-only',
                            )}
                        >
                            {(state) => searchStatus(t, search.state, search.count, state.count - recordCommands)}
                        </CommandStatus>
                    )}
                    <CommandEmpty>
                        {(state) => (state.empty && !state.loading ? t('command_palette.empty') : null)}
                    </CommandEmpty>
                    {/* Composed commands keep this order: what a search finds before what it creates. */}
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
                        <CommandGroup heading={t('command_palette.navigation')}>
                            {!panel.homeUrl && (
                                <CommandItem
                                    value={`page:${panel.path}`}
                                    label={t('pages.dashboard.title')}
                                    onSelect={() => visit(panel.path || '/')}
                                >
                                    <AliasedIcon alias="dashboardNavigationItem" fallback={LayoutGridIcon} />
                                    <Title>{t('pages.dashboard.title')}</Title>
                                </CommandItem>
                            )}
                            {(panel.navigation ?? []).flatMap((group) =>
                                group.items.flatMap((item) => [
                                    navigationItem(item, group.label),
                                    ...(item.children ?? []).map((child) => navigationItem(child, item.label)),
                                ]),
                            )}
                        </CommandGroup>
                        <GlobalSearchResults groups={search.groups} visit={visit} />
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
                        {menus.groups.map(
                            ({ heading, commands }) =>
                                commands.length > 0 && (
                                    <CommandGroup key={heading} heading={heading}>
                                        {commands.map((command) => (
                                            <CommandItem
                                                key={command.value}
                                                value={command.value}
                                                label={command.label}
                                                keywords={command.detail ? [command.detail] : undefined}
                                                data-checked={command.isCurrent}
                                                onSelect={() => select(command.run)}
                                            >
                                                {command.icon}
                                                <Title>{command.label}</Title>
                                                {command.detail && <Detail>{command.detail}</Detail>}
                                            </CommandItem>
                                        ))}
                                    </CommandGroup>
                                ),
                        )}
                        {panel.assistant && (
                            <CommandGroup heading={t('assistant.title')}>
                                <CommandItem
                                    value="assistant"
                                    label={t('assistant.ask')}
                                    onSelect={() => select(reachAssistant)}
                                >
                                    <MessageSquareTextIcon />
                                    <Title>{t('assistant.ask')}</Title>
                                </CommandItem>
                            </CommandGroup>
                        )}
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
                    <KeyHints />
                </Command>
            </CommandDialog>
            {menus.modals}
        </>
    );
}

// The registry's input sits in a filled box of a fixed height; this one keeps a field's plain boundary, surface and
// the density's control height. A phone has no Escape, so a button beside it closes the palette there.
function SearchInput({ placeholder }: { placeholder: string }) {
    const t = useTranslator();
    return (
        <div className="flex items-center gap-1 p-1 pb-0">
            <InputGroup className="h-control dark:bg-transparent">
                <InputGroupAddon>
                    <SearchIcon aria-hidden="true" />
                </InputGroupAddon>
                <CommandInput
                    render={<input data-slot="input-group-control" />}
                    aria-label={placeholder}
                    placeholder={placeholder}
                    className="w-full text-sm outline-hidden placeholder:text-muted-foreground"
                />
            </InputGroup>
            <DialogClose
                render={<Button variant="ghost" iconOnly className="sm:hidden" />}
                aria-label={t('layout.close')}
            >
                <XIcon aria-hidden="true" />
            </DialogClose>
        </div>
    );
}

// The arrows and Enter as icons, since a platform's names for them are English words outside Apple's, and Escape as the
// word on its key, which Apple's ⎋ glyph doesn't read as; a keyboard user hears the list's own semantics, so the hints
// are for the eye alone, and a touch screen, whatever its width, has none.
function KeyHints() {
    const t = useTranslator();
    return (
        <div
            aria-hidden="true"
            className="-mx-1 -mb-1 mt-1 flex flex-wrap items-center gap-x-4 gap-y-1 border-t px-3 py-2 text-xs text-muted-foreground max-md:hidden pointer-coarse:hidden"
        >
            <span className="flex items-center gap-1.5">
                <KbdGroup>
                    <Kbd>
                        <ArrowUpIcon />
                    </Kbd>
                    <Kbd>
                        <ArrowDownIcon />
                    </Kbd>
                </KbdGroup>
                {t('command_palette.keys.move')}
            </span>
            <span className="flex items-center gap-1.5">
                <Kbd>
                    <CornerDownLeftIcon />
                </Kbd>
                {t('command_palette.keys.open')}
            </span>
            <span className="flex items-center gap-1.5">
                <Kbd>{t('command_palette.keys.escape')}</Kbd>
                {t('command_palette.keys.close')}
            </span>
        </div>
    );
}
