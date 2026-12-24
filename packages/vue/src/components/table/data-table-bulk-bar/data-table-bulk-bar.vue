<script setup lang="ts">
import {
    builtinLabel,
    builtinName,
    listUrl,
    type Action,
    type ActionGroup,
    type BulkActionNames,
    type RecordActionState,
    type Records,
    type Resource,
    type TableQuery,
} from '@halogenhq/core';
import { actionsOf, linkedAction, optimisticRows, type RunOptions } from '@halogenhq/core/action-run';
import { offerContext } from '@halogenhq/core/assistant-context';
import {
    bulkActionUrl,
    bulkSelection,
    isInSelection,
    isOfferedOnPage,
    recordsTotal,
    selectionCount,
    type Selection,
} from '@halogenhq/core/table';
import { computed, inject, watchPostEffect } from 'vue';
import { ActionGroupMenu } from '@/components/actions/action-group-menu';
import type { ActionRunner } from '@/components/actions/action-runner';
import { ActionMenuItem, ActionTrigger } from '@/components/actions/action-trigger';
import { actionLabel } from '@/components/actions/builtin-actions';
import { isDestructive, linkedOnNone, useResourceActions } from '@/components/actions/header-actions';
import SelectionBar from '@/components/patterns/selection-bar.vue';
import { Toolbar } from '@/components/patterns/toolbar';
import { SELECTION_PLACE } from '@/components/table/selection-place';
import { DropdownMenuGroup, DropdownMenuLabel } from '@/components/ui/dropdown-menu';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { toast } from '@/lib/toast';
import { useActionLink } from '@/lib/use-action-link';
import { useSnapshot } from '@/lib/use-snapshot';

// The toolbar's own actions, which stay in its row, and the bulk actions, which the selection bar shows. A row deselected
// once every matching record is selected goes in the run's `except`. A bulk action that requires versions sends each
// selected row's version as its page showed it, so that the server rejects a record changed since; every matching record
// carries none, so such an action stays disabled while they are all selected.
const {
    selection,
    resource,
    records,
    query,
    url: embeddedUrl,
    runner,
    states,
    allowed,
    tableProp,
    offersPage,
} = defineProps<{
    selection: Selection;
    resource: Resource;
    records: Records;
    query: TableQuery;
    // Of a table that another page embeds, such as a relation manager's, in place of the list's own.
    url?: string;
    runner: ActionRunner;
    // By the name of each toolbar action that runs on no record.
    states: Record<string, RecordActionState>;
    // By the record's route key.
    allowed: BulkActionNames;
    // The page prop of a table that another page embeds, such as a relation manager's, whose rows show an optimistic
    // bulk action's outcome. A list's rows are the page's own `records`.
    tableProp?: string;
    // Whether the selection bar offers the page's records, where no checkbox selects them.
    offersPage?: boolean;
}>();
const emit = defineEmits<{
    clear: [];
    // Moves the focus once an action's success clears the selection, since the bar that it ran from is gone.
    deselected: [];
}>();

const NO_STATE: RecordActionState = {};

const t = useTranslator();
const panel = usePanel();
const { place } = inject(SELECTION_PLACE)!;
const plural = computed(() => new Intl.PluralRules(panel.value.locale));
const base = computed(() => embeddedUrl ?? listUrl(panel.value.path, resource));
const resourceActions = useResourceActions(
    () => resource,
    () => ({ run: runner.run, running: runner.running.value }),
    () => embeddedUrl,
);

const shown = useSnapshot(selection, (snapshot) => snapshot);
const total = computed(() => recordsTotal(records, resource.table.countLimit));
const count = computed(() => selectionCount(shown.value, total.value));

// A list's selection is a chip of the assistant's, off until the user turns it on, which shares the selection as it is
// when the message goes. Its words stay as the selection changes, so that the chip stays as the user set it.
const isShared = computed(() => count.value > 0 && tableProp === undefined);
watchPostEffect((onCleanup) => {
    if (!isShared.value) return;
    const { slug, pluralModelLabel } = resource;
    onCleanup(
        offerContext({
            type: 'selection',
            resource: slug,
            label: t('assistant.context.selection', { label: pluralModelLabel }),
            read: () => ({
                type: 'selection',
                resource: slug,
                selection: bulkSelection(selection.getSnapshot()),
                query: window.location.search.slice(1),
            }),
        }),
    );
});

// The model's labels are its singular and its plural, so a locale's other plural forms take the plural.
const label = (of: number) =>
    t('table.records', {
        count: of,
        label: plural.value.select(of) === 'one' ? resource.modelLabel : resource.pluralModelLabel,
    });
const urlOf = (action: Action) => bulkActionUrl(base.value, action, query, shown.value.allMatching);

function run(action: Action, trigger: HTMLElement | null, chosen = shown.value) {
    const { allMatching, except, keys } = chosen;
    const chosenCount = selectionCount(chosen, total.value);
    if (action.resourceAction) {
        const denial = states[action.name]?.authorizationNotification;
        if (denial) return void toast({ status: 'danger', title: denial });
        return resourceActions.run(action, trigger);
    }
    // The bulk export opens the export's dialog, whose file holds the selection, or every matching record.
    if (builtinName(action) === 'export')
        return resourceActions.exportSelection(
            allMatching ? { action, except, count: chosenCount } : { action, keys: [...keys], count: chosenCount },
        );
    const options: RunOptions = {
        selection: bulkSelection(chosen, action.requiresVersion ? selection.versions() : undefined),
        // A modal without a heading of its own names what the action runs on, and the built-in delete what goes.
        heading: t('actions.modal.heading_records', {
            label: actionLabel(action, t, true),
            records: label(chosenCount),
        }),
        onSuccess: () => {
            if (!action.deselectRecordsAfterCompletion) return;
            selection.clear();
            emit('deselected');
        },
    };
    if (action.optimistic) {
        options.optimistic = optimisticRows(
            resource.recordRouteKeyName,
            (key) => isInSelection(chosen, key) && (allowed[key]?.includes(action.name) ?? false),
            action.optimistic,
            tableProp,
        );
    }
    const builtin = builtinName(action);
    if (builtin === 'delete' || builtin === 'force-delete') {
        options.description = t('table.bulk_delete.description', { label: resource.pluralModelLabel });
        // A delete that the trash can undo asks for no confirmation.
        if (allMatching && action.requiresConfirmation) options.countToType = chosenCount;
        if (builtin === 'delete' && builtinLabel(action, t) !== undefined) {
            options.heading = t('table.bulk_delete.heading', { records: label(chosenCount) });
            options.submit = t('table.bulk_delete.submit', { records: label(chosenCount) });
        }
    }
    runner.run(action, urlOf(action), trigger, options);
}
// A list's address may name one of the toolbar's actions, with the keys of the records that a bulk action runs on. The
// list selects those, so that the user sees them, and may go on with them after a cancel.
useActionLink((link) => {
    if (embeddedUrl !== undefined) return false;
    const actions = actionsOf(resource.table.toolbarActions);
    const bulk = actions.find((action) => action.name === link.action && !action.resourceAction);
    if (bulk && link.records.length > 0) {
        selection.selectOnly(link.records, link.versions);
        run(linkedAction(bulk), null, selection.getSnapshot());
        return true;
    }
    const action = linkedOnNone(
        link,
        actions.filter((candidate) => candidate.resourceAction),
        states,
    );
    if (action) run(action, null);
    return action !== undefined;
});
const isRunning = (action: Action) =>
    action.resourceAction ? resourceActions.isRunning(action) : runner.running.value === urlOf(action);
const selectedState = (action: Action): RecordActionState =>
    shown.value.allMatching && action.requiresVersion
        ? { disabled: true, tooltip: t('table.selection.rows_only') }
        : NO_STATE;

// The selection bar offers every matching record only when a bulk action may run on that many.
const canSelectAll = computed(() => {
    const { selectCurrentPageOnly, maxSelectableRecords } = resource.table;
    return (
        !shown.value.allMatching &&
        !selectCurrentPageOnly &&
        total.value !== null &&
        total.value > records.data.length &&
        total.value <= maxSelectableRecords &&
        shown.value.page === 'all'
    );
});
const offersShown = computed(() => !!offersPage && !shown.value.allMatching && shown.value.page !== 'all');
const selectAllLabel = computed(() => {
    if (offersShown.value) return t('table.selection.select_shown', { count: records.data.length });
    return canSelectAll.value ? t('table.selection.select_all', { count: total.value! }) : undefined;
});
const selectAll = () => (offersShown.value ? selection.togglePage(true) : selection.selectAll());
const countLabel = computed(() => {
    const { allMatching, except } = shown.value;
    if (!allMatching) return t('table.selection.count', { count: count.value });
    return except.length && total.value !== null
        ? t('table.selection.all_matching_except', { count: count.value, records: label(total.value) })
        : t('table.selection.all_matching', { records: label(count.value) });
});

type Item = { key: string; action: Action; group?: undefined } | { key: string; group: ActionGroup; actions: Action[] };
// The actions that run on no record, alone or in groups of their own, show when the user may run them.
const items = computed(() =>
    resource.table.toolbarActions.flatMap((item, index): Item[] => {
        const actions = 'group' in item ? actionsOf(item.group) : [item];
        const own = actions.filter((action) => action.resourceAction && states[action.name]);
        // A group of bulk actions too gives its bulk actions to the selection bar, and its others to the toolbar.
        if (!('group' in item) || !actions.every((action) => action.resourceAction))
            return own.map((action) => ({ key: action.name, action }));
        if (!own.length) return [];
        return [{ key: `group-${index}`, group: { ...item, size: item.size ?? 'md' }, actions: own }];
    }),
);
const runningIn = (group: ActionGroup) => actionsOf(group.group).find(isRunning)?.name;
// The destructive actions come last, as in a page's header.
const bulkActions = computed(() => {
    const offered = actionsOf(resource.table.toolbarActions)
        .filter((action) => !action.resourceAction && isOfferedOnPage(builtinName(action), action.name, allowed))
        .map((action) => ({ key: action.name, action }));
    return [
        ...offered.filter(({ action }) => !isDestructive(action)),
        ...offered.filter(({ action }) => isDestructive(action)),
    ];
});
// A toolbar's action is a button of the row's height, and a bulk action small text in the table's header, whose
// confirmation is what fills the danger color.
const sized = (action: Action, size: 'sm' | 'md') => ({ ...action, size: action.size ?? size });
</script>

<template>
    <Toolbar
        v-if="items.length > 0"
        :items="items"
        :label="t('table.actions.label')"
        class="min-w-8 flex-1 justify-end pointer-coarse:min-w-11"
    >
        <template #control="{ item }">
            <ActionGroupMenu
                v-if="item.group"
                :group="item.group"
                :states="states"
                :running="runningIn(item.group)"
                @run="run"
            />
            <ActionTrigger
                v-else
                :action="sized(item.action, 'md')"
                :state="states[item.action.name]!"
                view="button"
                :running="isRunning(item.action)"
                @run="(element) => run(item.action, element)"
            />
        </template>
        <template #menuItem="{ item }">
            <DropdownMenuGroup v-if="item.group">
                <DropdownMenuLabel v-if="item.group.label">{{ item.group.label }}</DropdownMenuLabel>
                <ActionMenuItem
                    v-for="action in item.actions"
                    :key="action.name"
                    :action="action"
                    :state="states[action.name]!"
                    :running="isRunning(action)"
                    @run="run(action, null)"
                />
            </DropdownMenuGroup>
            <ActionMenuItem
                v-else
                :action="item.action"
                :state="states[item.action.name]!"
                :running="isRunning(item.action)"
                @run="run(item.action, null)"
            />
        </template>
    </Toolbar>
    <Teleport v-if="place && count > 0" :to="place">
        <SelectionBar
            class="flex-1"
            :label="t('table.selection.bar', { label: resource.pluralModelLabel })"
            :count="countLabel"
            :select-all="selectAllLabel"
            :actions="bulkActions"
            @select-all="selectAll"
            @clear="emit('clear')"
        >
            <template #control="{ item: { action } }">
                <ActionTrigger
                    :action="sized(action, 'sm')"
                    :state="selectedState(action)"
                    view="link"
                    bulk
                    :running="isRunning(action)"
                    @run="(element) => run(action, element)"
                />
            </template>
            <template #menuItem="{ item: { action } }">
                <ActionMenuItem
                    :action="action"
                    :state="selectedState(action)"
                    bulk
                    :running="isRunning(action)"
                    @run="run(action, null)"
                />
            </template>
        </SelectionBar>
    </Teleport>
    <component :is="resourceActions.dialog" />
</template>
