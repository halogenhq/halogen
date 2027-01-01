<script module lang="ts">
    import { startsWords, type Translator, availableKeys } from '@halogenhq/core';
    import type { SearchFilter } from '@ui-sdk/core/command';
    import { fuzzyScore } from '@ui-sdk/core/text-match';
    import { RECORD_VALUE } from '@/components/global-search-results.svelte';
    import type { GlobalSearchState } from '@/lib/use-global-search.svelte';

    // The server already matched and ordered the global search's records. The panel's own commands match by the starts of
    // their words, which letters scattered across a label don't, and a keyword counts a little less than the label.
    const wordScore = (text: string, query: string) =>
        startsWords(text, query) ? Math.max(fuzzyScore(text, query), 0.01) : 0;
    const filter: SearchFilter<string> = (item, query) =>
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
</script>

<script lang="ts">
    import {
        isPanelUrl,
        openSavedView,
        recentRecords,
        recentRecordUrl,
        rememberedUrl,
        trim,
        type NavigationItem,
        type SavedViewLink,
        pageKeyBindings,
    } from '@halogenhq/core';
    import { RECORD_MODAL_VISIT, recordModalUrl } from '@halogenhq/core/record-modal';
    import { router, usePage } from '@inertiajs/svelte';
    import BookmarkIcon from '@lucide/svelte/icons/bookmark';
    import FileTextIcon from '@lucide/svelte/icons/file-text';
    import HistoryIcon from '@lucide/svelte/icons/history';
    import KeyboardIcon from '@lucide/svelte/icons/keyboard';
    import LayoutGridIcon from '@lucide/svelte/icons/layout-grid';
    import MessageSquareTextIcon from '@lucide/svelte/icons/message-square-text';
    import PlusIcon from '@lucide/svelte/icons/plus';
    import ZapIcon from '@lucide/svelte/icons/zap';
    import { CommandStatus } from '@ui-sdk/svelte/command';
    import { ActionRunnerModal } from '@/components/actions/action-runner';
    import AliasedIcon from '@/components/aliased-icon.svelte';
    import { reachAssistant } from '@/components/assistant/assistant-button';
    import GlobalSearchResults from '@/components/global-search-results.svelte';
    import Icon from '@/components/icon.svelte';
    import CommandRow from '@/components/shell/command-row.svelte';
    import {
        Command,
        CommandDialog,
        CommandEmpty,
        CommandGroup,
        CommandList,
        CommandShortcut,
    } from '@/components/ui/command';
    import { cn } from '@/lib/cn';
    import { useJson } from '@/lib/http.svelte';
    import { useTranslator } from '@/lib/i18n';
    import { useAuth, usePanel } from '@/lib/panel-context.svelte';
    import { useGlobalSearch } from '@/lib/use-global-search.svelte';
    import { useRegisteredKeyBindings } from '@/lib/use-key-bindings.svelte';
    import { useListAnnouncement } from '@/lib/use-list-announcement.svelte';
    import KeyHints from './key-hints.svelte';
    import { useMenuCommands } from './menu-commands.svelte';
    import RowText from './row-text.svelte';
    import SearchInput from './search-input.svelte';

    // The sidebar's pages arrive without the user's forbidden resources, which the server already left out.
    let {
        open = $bindable(),
        onShowShortcuts,
    }: {
        open: boolean;
        // Runs once the palette has closed.
        onShowShortcuts: () => void;
    } = $props();
    const page = usePage();
    const context = usePanel();
    const auth = useAuth();
    const t = useTranslator();
    const announcement = useListAnnouncement();
    const search = useGlobalSearch();
    const bindings = useRegisteredKeyBindings();
    const panel = $derived(context.current);
    const homeLabel = $derived(panel.homeLabel ?? t('pages.dashboard.title'));
    const owner = $derived({ auth: auth.current, panel });
    const actions = $derived(pageKeyBindings(bindings.current.filter((binding) => !binding.onRow)));
    // The records as they were when the palette opened.
    const recent = $derived(open ? recentRecords(owner) : []);
    let isSearching = $state(false);

    // What to run once the palette has closed and returned the focus, such as an action whose modal takes it next.
    let pending: (() => void) | undefined;
    function select(run: () => void) {
        pending = run;
        open = false;
    }
    // A list opens as the user left it.
    const addressOf = (url: string) => (isPanelUrl(url, panel.path) ? rememberedUrl(owner, url) : url);
    function go(url: string, newTab = false) {
        if (newTab) window.open(url, '_blank', 'noopener,noreferrer');
        else if (isPanelUrl(url, panel.path)) router.visit(addressOf(url));
        else window.location.assign(url);
    }
    const visit = (url: string, newTab?: boolean) => select(() => go(url, newTab));
    // A simple resource's list opens its create modal over itself, keeping its query, rather than loading again.
    function create(target: string) {
        const isHere =
            pathnameOf(target) === pathnameOf(page.url) &&
            new URL(target, 'http://localhost').searchParams.has('create');
        if (isHere) select(() => router.visit(recordModalUrl(page.url, null), RECORD_MODAL_VISIT));
        else visit(target);
    }

    // The palette opens again on an empty field, so it forgets the last search's records.
    function finish(isOpen: boolean) {
        if (isOpen) return;
        search.setQuery('');
        isSearching = false;
        const run = pending;
        pending = undefined;
        run?.();
    }

    const menus = useMenuCommands(() => isSearching, go);
    const views = useJson<SavedViewLink[]>(() =>
        isSearching && panel.hasSavedViews ? `${panel.path}/saved-views` : null,
    );
    const creatable = $derived(panel.creatableResources ?? []);
    // The records' commands, each result's with its actions' and a group's link to the rest, which the status leaves out of
    // the other commands' count.
    const recordCommands = $derived(
        search.groups.reduce(
            (count, group) =>
                count +
                group.results.reduce((commands, result) => commands + 1 + (result.actions?.length ?? 0), 0) +
                (group.allResultsUrl ? 1 : 0),
            0,
        ),
    );
</script>

{#snippet navigationItem(item: NavigationItem, place: string | undefined)}
    <CommandRow
        value={`page:${item.url}`}
        label={item.label}
        keywords={place ? [place] : undefined}
        href={addressOf(item.url)}
        onSelect={() => visit(item.url, item.openUrlInNewTab)}
    >
        {#if item.icon}<Icon name={item.icon} />{:else}<FileTextIcon />{/if}
        <RowText title={item.label} detail={place} />
    </CommandRow>
{/snippet}

<CommandDialog
    bind:open
    onOpenChangeComplete={finish}
    title={t('command_palette.title')}
    description={t('command_palette.description')}
    class="grid-rows-[minmax(0,1fr)] max-sm:top-0 max-sm:h-(--visual-viewport-height,100dvh) max-sm:max-w-none max-sm:rounded-none! max-sm:pt-[env(safe-area-inset-top)] sm:top-[12%] sm:max-h-[min(38.75rem,76dvh)] sm:max-w-160"
>
    <Command
        class="p-0 max-sm:rounded-none!"
        {filter}
        status={search.status}
        {announcement}
        onQueryChange={(query, details) => {
            isSearching = trim(query) !== '';
            search.setQuery(query, details);
        }}
    >
        <SearchInput placeholder={t('command_palette.placeholder')} />
        {#if search.isEnabled}
            <CommandStatus
                class={cn(
                    'px-4 pt-3 text-xs text-muted-foreground empty:hidden',
                    search.state === 'found' && 'sr-only',
                )}
            >
                {#snippet children(state)}{searchStatus(
                        t,
                        search.state,
                        search.count,
                        state.count - recordCommands,
                    )}{/snippet}
            </CommandStatus>
        {/if}
        <CommandEmpty>
            {#snippet children(state)}{#if state.empty && !state.loading}{t('command_palette.empty')}{/if}{/snippet}
        </CommandEmpty>
        <!-- Composed commands keep this order: what a search finds before what it creates. -->
        <CommandList class="max-h-none min-h-0 flex-1 p-1 **:[[cmdk-group-heading]]:px-3!">
            {#if recent.length > 0}
                <CommandGroup heading={t('command_palette.recent')}>
                    {#each recent as record (`${record.slug}/${record.key}`)}
                        <CommandRow
                            value={`recent:${record.slug}/${record.key}`}
                            label={record.title}
                            keywords={[record.label]}
                            href={recentRecordUrl(panel.path, record)}
                            onSelect={() => visit(recentRecordUrl(panel.path, record))}
                        >
                            <HistoryIcon />
                            <RowText title={record.title} detail={record.label} />
                        </CommandRow>
                    {/each}
                </CommandGroup>
            {/if}
            <CommandGroup heading={t('command_palette.navigation')}>
                {#if !panel.homeUrl}
                    <CommandRow
                        value={`page:${panel.path}`}
                        label={homeLabel}
                        href={addressOf(panel.path || '/')}
                        onSelect={() => visit(panel.path || '/')}
                    >
                        <AliasedIcon alias="dashboardNavigationItem" fallback={LayoutGridIcon} />
                        <RowText title={homeLabel} />
                    </CommandRow>
                {/if}
                {#each panel.navigation ?? [] as group, index (index)}
                    {#each group.items as item (item.url)}
                        {@render navigationItem(item, group.label ?? undefined)}
                        {#each item.children ?? [] as child (child.url)}
                            {@render navigationItem(child, item.label)}
                        {/each}
                    {/each}
                {/each}
            </CommandGroup>
            {#if views.data?.length}
                <CommandGroup heading={t('command_palette.views')}>
                    {#each views.data as view (view.id)}
                        <CommandRow
                            value={`view:${view.id}`}
                            label={view.name}
                            keywords={[view.listLabel]}
                            onSelect={() => select(() => openSavedView(owner, view))}
                        >
                            <BookmarkIcon />
                            <RowText title={view.name} detail={view.listLabel} />
                        </CommandRow>
                    {/each}
                </CommandGroup>
            {/if}
            <GlobalSearchResults groups={search.groups} {visit} />
            {#if creatable.length > 0 || actions.length > 0}
                <CommandGroup heading={t('command_palette.actions')}>
                    {#each creatable as resource (resource.url)}
                        {@const label = t('command_palette.create', { label: resource.modelLabel })}
                        <CommandRow
                            value={`create:${resource.url}`}
                            {label}
                            href={resource.url}
                            onSelect={() => create(resource.url)}
                        >
                            <PlusIcon />
                            <RowText title={label} />
                        </CommandRow>
                    {/each}
                    {#each actions as action (action.id)}
                        {@const keys = availableKeys(action.keys)}
                        <CommandRow
                            value={`action:${action.id}`}
                            label={action.label}
                            shortcut={keys || undefined}
                            disabled={!(action.isEnabled?.() ?? true)}
                            onSelect={() => select(action.run)}
                        >
                            <ZapIcon />
                            <RowText title={action.label} />
                            {#if keys}<CommandShortcut />{/if}
                        </CommandRow>
                    {/each}
                </CommandGroup>
            {/if}
            {#each menus.groups as { heading, commands } (heading)}
                {#if commands.length > 0}
                    <CommandGroup {heading}>
                        {#each commands as command (command.value)}
                            {@const { name, alias, fallback: Fallback } = command.icon}
                            <CommandRow
                                value={command.value}
                                label={command.label}
                                keywords={command.detail ? [command.detail] : undefined}
                                data-checked={command.isCurrent}
                                onSelect={() => select(command.run)}
                            >
                                {#if name}
                                    <Icon {name} />
                                {:else if alias}
                                    <AliasedIcon {alias} fallback={Fallback} />
                                {:else}
                                    <Fallback />
                                {/if}
                                <RowText title={command.label} detail={command.detail} />
                            </CommandRow>
                        {/each}
                    </CommandGroup>
                {/if}
            {/each}
            {#if panel.assistant}
                <CommandGroup heading={t('assistant.title')}>
                    <CommandRow value="assistant" label={t('assistant.ask')} onSelect={() => select(reachAssistant)}>
                        <MessageSquareTextIcon />
                        <RowText title={t('assistant.ask')} />
                    </CommandRow>
                </CommandGroup>
            {/if}
            <CommandGroup heading={t('command_palette.help')}>
                <CommandRow
                    value="shortcuts"
                    label={t('shortcuts.title')}
                    shortcut="?"
                    onSelect={() => select(onShowShortcuts)}
                >
                    <KeyboardIcon />
                    <RowText title={t('shortcuts.title')} />
                    <CommandShortcut />
                </CommandRow>
            </CommandGroup>
        </CommandList>
        <KeyHints />
    </Command>
</CommandDialog>
{#each menus.runners as runner, index (index)}<ActionRunnerModal {runner} />{/each}
