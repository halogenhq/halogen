<script setup lang="ts">
import {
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
import { linkedOnNone } from '@halogenhq/core/action-items';
import { actionsOf, linkedAction } from '@halogenhq/core/action-run';
import { offerContext, sharedPlace } from '@halogenhq/core/assistant-context';
import {
    bulkActionState,
    bulkActionUrl,
    bulkExport,
    bulkRun,
    bulkSelection,
    offeredBulkActions,
    recordsTotal,
    selectionCount,
    selectionWords,
    type Selection,
} from '@halogenhq/core/table';
import { computed, inject, watchPostEffect } from 'vue';
import { ActionGroupMenu } from '@/components/actions/action-group-menu';
import type { ActionRunner } from '@/components/actions/action-runner';
import { ActionMenuItem, ActionTrigger } from '@/components/actions/action-trigger';
import { useResourceActions } from '@/components/actions/header-actions';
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

const t = useTranslator();
const panel = usePanel();
const { place } = inject(SELECTION_PLACE)!;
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
    const place = sharedPlace(resource);
    if (!isShared.value || !place) return;
    const { pluralModelLabel } = resource;
    onCleanup(
        offerContext({
            type: 'selection',
            resource: place.resource,
            label: t('assistant.context.selection', { label: pluralModelLabel }),
            read: () => ({
                type: 'selection',
                ...place,
                selection: bulkSelection(selection.getSnapshot()),
                query: window.location.search.slice(1),
            }),
        }),
    );
});

const urlOf = (action: Action) => bulkActionUrl(base.value, action, query, shown.value.allMatching);

function run(action: Action, trigger: HTMLElement | null, chosen = shown.value) {
    if (action.resourceAction) {
        const denial = states[action.name]?.authorizationNotification;
        if (denial) return void toast({ status: 'danger', title: denial });
        return resourceActions.run(action, trigger);
    }
    // The bulk export opens the export's dialog, whose file holds the selection, or every matching record.
    if (builtinName(action) === 'export')
        return resourceActions.exportSelection(bulkExport(action, chosen, total.value));
    const options = bulkRun(action, chosen, {
        selection,
        resource,
        total: total.value,
        allowed,
        tableProp,
        t,
        locale: panel.value.locale,
        onDeselected: () => emit('deselected'),
    });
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
const selectedState = (action: Action) => bulkActionState(action, shown.value, { resource, total: total.value, t });

const offered = computed(() => offeredBulkActions(resource, allowed));
const words = computed(() =>
    selectionWords(selection, shown.value, {
        resource,
        records,
        actions: offered.value,
        offersPage,
        t,
        locale: panel.value.locale,
    }),
);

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
const bulkActions = computed(() => offered.value.map((action) => ({ key: action.name, action })));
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
            :count="words.count"
            :select-all="words.selectAll?.label"
            :actions="bulkActions"
            @select-all="words.selectAll?.onSelect()"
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
