<script lang="ts">
import { startsWords, availableKeys } from '@halogenhq/core';
import type { ListFilter } from '@ui-sdk/vue/command';
import { fuzzyScore } from '@ui-sdk/vue/text-match';
import { RECORD_VALUE } from '@/components/global-search-results';

// The server already matched and ordered the global search's records. The panel's own commands match by the starts of
// their words, which letters scattered across a label don't, and a keyword counts a little less than the label.
const wordScore = (text: string, query: string) =>
    startsWords(text, query) ? Math.max(fuzzyScore(text, query), 0.01) : 0;
const filter: ListFilter<string> = (item, query) =>
    item.value.startsWith(RECORD_VALUE) ||
    Math.max(wordScore(item.label, query), ...(item.keywords ?? []).map((word) => wordScore(word, query) * 0.9));

const pathnameOf = (url: string) => new URL(url, 'http://localhost').pathname;
</script>

<script setup lang="ts">
import {
    isPanelUrl,
    openSavedView,
    recentRecords,
    recentRecordUrl,
    rememberedUrl,
    trim,
    type SavedViewLink,
    pageKeyBindings,
} from '@halogenhq/core';
import { RECORD_MODAL_VISIT, recordModalUrl } from '@halogenhq/core/record-modal';
import { router, usePage } from '@inertiajs/vue3';
import {
    BookmarkIcon,
    HistoryIcon,
    KeyboardIcon,
    MessageSquareTextIcon,
    PlusIcon,
    ZapIcon,
    LayoutGridIcon,
} from '@lucide/vue';
import { CommandStatus } from '@ui-sdk/vue/command';
import { computed, ref } from 'vue';
import AliasedIcon from '@/components/aliased-icon.vue';
import { reachAssistant } from '@/components/assistant/assistant-button';
import { GlobalSearchResults } from '@/components/global-search-results';
import CommandRow from '@/components/shell/command-row.vue';
import { useMenuCommands } from '@/components/shell/menu-commands';
import {
    Command,
    CommandDialog,
    CommandEmpty,
    CommandGroup,
    CommandList,
    CommandShortcut,
} from '@/components/ui/command';
import { useJson } from '@/lib/http';
import { useTranslator } from '@/lib/i18n';
import { useAuth, usePanel } from '@/lib/panel-context';
import { useGlobalSearch } from '@/lib/use-global-search';
import { useRegisteredKeyBindings } from '@/lib/use-key-bindings';
import { useListAnnouncement } from '@/lib/use-list-announcement';
import { cn } from '@/lib/cn';
import KeyHints from './key-hints.vue';
import NavigationRow from './navigation-row.vue';
import RowDetail from './row-detail.vue';
import RowTitle from './row-title.vue';
import SearchInput from './search-input.vue';

// The sidebar's pages arrive without the user's forbidden resources, which the server already left out.
const open = defineModel<boolean>('open', { required: true });
// `showShortcuts` runs once the palette has closed.
const emit = defineEmits<{ showShortcuts: [] }>();
const page = usePage();
const panel = usePanel();
const auth = useAuth();
const t = useTranslator();
const homeLabel = computed(() => panel.value.homeLabel ?? t('pages.dashboard.title'));
const announcement = useListAnnouncement();
const { isEnabled, groups: found, count, state, status, setQuery } = useGlobalSearch();
const owner = () => ({ auth: auth.value, panel: panel.value });

const bindings = useRegisteredKeyBindings();
const actions = computed(() =>
    pageKeyBindings(bindings.value.filter((binding) => !binding.onRow)).map((binding) => ({
        ...binding,
        keys: availableKeys(binding.keys),
    })),
);
// The records as they were when the palette opened.
const recent = computed(() => (open.value ? recentRecords(owner()) : []));
const navigation = computed(() =>
    (panel.value.navigation ?? []).flatMap((group) =>
        group.items.flatMap((item) => [
            { item, place: group.label ?? undefined },
            ...(item.children ?? []).map((child) => ({ item: child, place: item.label })),
        ]),
    ),
);
const creatable = computed(() =>
    (panel.value.creatableResources ?? []).map((resource) => ({
        url: resource.url,
        label: t('command_palette.create', { label: resource.modelLabel }),
    })),
);

// What to run once the palette has closed and returned the focus, such as an action whose modal takes it next.
let pending: (() => void) | undefined;
function select(run: () => void) {
    pending = run;
    open.value = false;
}
// A list opens as the user left it.
const addressOf = (url: string) => (isPanelUrl(url, panel.value.path) ? rememberedUrl(owner(), url) : url);
function go(url: string, newTab = false) {
    if (newTab) window.open(url, '_blank', 'noopener,noreferrer');
    else if (isPanelUrl(url, panel.value.path)) router.visit(addressOf(url));
    else window.location.assign(url);
}
const visit = (url: string, newTab?: boolean) => select(() => go(url, newTab));
// A simple resource's list opens its create modal over itself, keeping its query, rather than loading again.
function create(target: string) {
    const { url } = page;
    if (pathnameOf(target) === pathnameOf(url) && new URL(target, 'http://localhost').searchParams.has('create')) {
        select(() => router.visit(recordModalUrl(url, null), RECORD_MODAL_VISIT));
    } else visit(target);
}

const isSearching = ref(false);
const { groups: menus, modals } = useMenuCommands(isSearching, go);
const { data: views } = useJson<SavedViewLink[]>(() =>
    isSearching.value && panel.value.hasSavedViews ? `${panel.value.path}/saved-views` : null,
);

function search(query: string, details?: { composing?: boolean }) {
    isSearching.value = trim(query) !== '';
    setQuery(query, details);
}

function settle(isOpen: boolean) {
    if (isOpen) return;
    // The palette opens again on an empty field, so it forgets the last search's records.
    search('');
    const run = pending;
    pending = undefined;
    run?.();
}

// The records' commands, each result's with its actions' and a group's link to the rest, which the status leaves out of
// the other commands' count.
const recordCommands = computed(() =>
    found.value.reduce(
        (total, group) =>
            total +
            group.results.reduce((commands, result) => commands + 1 + (result.actions?.length ?? 0), 0) +
            (group.allResultsUrl ? 1 : 0),
        0,
    ),
);

function searchStatus(shown: number): string {
    switch (state.value) {
        case 'loading':
            return t('global_search.searching');
        case 'throttled':
            return t('global_search.throttled');
        case 'failed':
            return t('global_search.failed');
        case 'found': {
            // Heard alone, since the list shows them. With no command at all, its empty state speaks instead.
            const others = shown - recordCommands.value;
            return count.value + others > 0 ? t('controls.results', { count: count.value || others }) : '';
        }
        case 'idle':
            return '';
    }
}
</script>

<template>
    <CommandDialog
        v-model:open="open"
        :title="t('command_palette.title')"
        :description="t('command_palette.description')"
        class="grid-rows-[minmax(0,1fr)] max-sm:top-0 max-sm:h-(--visual-viewport-height,100dvh) max-sm:max-w-none max-sm:rounded-none! max-sm:pt-[env(safe-area-inset-top)] sm:top-[12%] sm:max-h-[min(38.75rem,76dvh)] sm:max-w-160"
        @open-change-complete="settle"
    >
        <Command
            class="p-0 max-sm:rounded-none!"
            :filter="filter"
            :status="status"
            :announcement="announcement"
            @query-change="search"
        >
            <SearchInput :placeholder="t('command_palette.placeholder')" />
            <CommandStatus
                v-if="isEnabled"
                v-slot="{ state: shown }"
                :class="cn('px-4 pt-3 text-xs text-muted-foreground empty:hidden', state === 'found' && 'sr-only')"
                >{{ searchStatus(shown.count) }}</CommandStatus
            >
            <CommandEmpty v-slot="{ state: shown }"
                ><template v-if="shown.empty && !shown.loading">{{
                    t('command_palette.empty')
                }}</template></CommandEmpty
            >
            <!-- Composed commands keep this order: what a search finds before what it creates. -->
            <CommandList class="max-h-none min-h-0 flex-1 p-1 **:[[cmdk-group-heading]]:px-3!">
                <CommandGroup v-if="recent.length > 0" :heading="t('command_palette.recent')">
                    <CommandRow
                        v-for="record in recent"
                        :key="`${record.slug}/${record.key}`"
                        :value="`recent:${record.slug}/${record.key}`"
                        :label="record.title"
                        :keywords="[record.label]"
                        :href="recentRecordUrl(panel.path, record)"
                        @select="() => visit(recentRecordUrl(panel.path, record))"
                    >
                        <HistoryIcon />
                        <RowTitle>{{ record.title }}</RowTitle>
                        <RowDetail>{{ record.label }}</RowDetail>
                    </CommandRow>
                </CommandGroup>
                <CommandGroup :heading="t('command_palette.navigation')">
                    <CommandRow
                        v-if="!panel.homeUrl"
                        :value="`page:${panel.path}`"
                        :label="homeLabel"
                        :href="addressOf(panel.path || '/')"
                        @select="() => visit(panel.path || '/')"
                    >
                        <AliasedIcon alias="dashboardNavigationItem" :fallback="LayoutGridIcon" />
                        <RowTitle>{{ homeLabel }}</RowTitle>
                    </CommandRow>
                    <NavigationRow
                        v-for="{ item, place } in navigation"
                        :key="item.url"
                        :item="item"
                        :place="place"
                        :href="addressOf(item.url)"
                        @select="() => visit(item.url, item.openUrlInNewTab)"
                    />
                </CommandGroup>
                <CommandGroup v-if="views?.length" :heading="t('command_palette.views')">
                    <CommandRow
                        v-for="view in views"
                        :key="view.id"
                        :value="`view:${view.id}`"
                        :label="view.name"
                        :keywords="[view.listLabel]"
                        @select="() => select(() => openSavedView(owner(), view))"
                    >
                        <BookmarkIcon />
                        <RowTitle>{{ view.name }}</RowTitle>
                        <RowDetail>{{ view.listLabel }}</RowDetail>
                    </CommandRow>
                </CommandGroup>
                <GlobalSearchResults :groups="found" @visit="visit" />
                <CommandGroup v-if="creatable.length > 0 || actions.length > 0" :heading="t('command_palette.actions')">
                    <CommandRow
                        v-for="resource in creatable"
                        :key="resource.url"
                        :value="`create:${resource.url}`"
                        :label="resource.label"
                        :href="resource.url"
                        @select="() => create(resource.url)"
                    >
                        <PlusIcon />
                        <RowTitle>{{ resource.label }}</RowTitle>
                    </CommandRow>
                    <CommandRow
                        v-for="action in actions"
                        :key="action.id"
                        :value="`action:${action.id}`"
                        :label="action.label"
                        :shortcut="action.keys || undefined"
                        :disabled="!(action.isEnabled?.() ?? true)"
                        @select="() => select(action.run)"
                    >
                        <ZapIcon />
                        <RowTitle>{{ action.label }}</RowTitle>
                        <CommandShortcut v-if="action.keys" />
                    </CommandRow>
                </CommandGroup>
                <template v-for="{ heading, commands } in menus" :key="heading">
                    <CommandGroup v-if="commands.length > 0" :heading="heading">
                        <CommandRow
                            v-for="command in commands"
                            :key="command.value"
                            :value="command.value"
                            :label="command.label"
                            :keywords="command.detail ? [command.detail] : undefined"
                            :data-checked="command.isCurrent"
                            @select="() => select(command.run)"
                        >
                            <component :is="command.icon" />
                            <RowTitle>{{ command.label }}</RowTitle>
                            <RowDetail v-if="command.detail">{{ command.detail }}</RowDetail>
                        </CommandRow>
                    </CommandGroup>
                </template>
                <CommandGroup v-if="panel.assistant" :heading="t('assistant.title')">
                    <CommandRow value="assistant" :label="t('assistant.ask')" @select="() => select(reachAssistant)">
                        <MessageSquareTextIcon />
                        <RowTitle>{{ t('assistant.ask') }}</RowTitle>
                    </CommandRow>
                </CommandGroup>
                <CommandGroup :heading="t('command_palette.help')">
                    <CommandRow
                        value="shortcuts"
                        :label="t('shortcuts.title')"
                        shortcut="?"
                        @select="() => select(() => emit('showShortcuts'))"
                    >
                        <KeyboardIcon />
                        <RowTitle>{{ t('shortcuts.title') }}</RowTitle>
                        <CommandShortcut />
                    </CommandRow>
                </CommandGroup>
            </CommandList>
            <KeyHints />
        </Command>
    </CommandDialog>
    <component :is="modal" v-for="(modal, index) in modals" :key="index" />
</template>
