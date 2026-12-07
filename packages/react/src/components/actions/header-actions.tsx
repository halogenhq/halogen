import {
    recordUrl,
    type Action,
    type ActionItem,
    type ActionView,
    type RecordActionState,
    type Resource,
    type ResourceRecord,
} from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { cn } from 'cn';
import { lazy, Suspense, useRef, useState, type ReactNode } from 'react';
import { ActionGroupMenu, actionsOf } from '@/components/actions/action-group-menu';
import { useActionRunner, type ActionRunner } from '@/components/actions/action-runner';
import { ActionTrigger } from '@/components/actions/action-trigger';
import { builtinName } from '@/components/actions/builtin-actions';
import { RecordActions } from '@/components/actions/record-actions';
import { useIsBelow } from '@/components/patterns/use-breakpoint';
import { useActionKeyBindings } from '@/hooks/use-key-bindings';
import { toast } from '@/lib/toast';

// Loaded when the import first opens, since it brings the CSV reader and the mapping form.
const ImportDialog = lazy(() =>
    import('@/components/import-dialog').then((module) => ({ default: module.ImportDialog })),
);

// Loaded when the export first opens, with its choice of columns and formats.
const ExportDialog = lazy(() =>
    import('@/components/export-dialog').then((module) => ({ default: module.ExportDialog })),
);

type Props = {
    resource: Resource;
    record: ResourceRecord;
    /** The page's header actions, such as the edit page's Delete. */
    actions: ActionItem[];
    /** What each is on the record, by name. */
    states: Record<string, RecordActionState>;
};

/**
 * The actions in a record page's header, as buttons that wrap, with the modal they open, which the page's address may
 * name as a deep link.
 */
export function HeaderActions({ resource, record, actions, states }: Props) {
    const { panel } = usePage().props;
    const base = `${panel.path}/${resource.slug}`;
    const runner = useActionRunner(resource.slug, base, actions, 'resource');
    const items = useFoldedActions(actions, (action) => !!states[action.name]);
    return (
        <>
            <RecordActions
                items={items}
                states={states}
                resource={resource}
                record={record}
                recordUrl={recordUrl(base, resource, record)}
                resourceUrl={base}
                runner={runner}
                view="button"
                className="flex-wrap"
            />
            {runner.modal}
        </>
    );
}

type ResourceHeaderProps = {
    resource: Resource;
    /** The header actions of the list or the create page, which run on no record. */
    actions: ActionItem[];
    /** What each is for the user, by name. The page doesn't show an action without one. */
    states: Record<string, RecordActionState>;
};

/** The actions in the header of a resource's list or create page, as buttons that wrap, with what they open. */
export function ResourceHeaderActions({ resource, actions, states }: ResourceHeaderProps) {
    const { panel } = usePage().props;
    const runner = useActionRunner(resource.slug, `${panel.path}/${resource.slug}`, undefined, 'resource');
    const resourceActions = useResourceActions(resource, runner);
    const items = useFoldedActions(actions, (action) => !!states[action.name]);
    return (
        <>
            <ResourceActions items={items} states={states} actions={resourceActions} className="flex-wrap" />
            {runner.modal}
            {resourceActions.dialog}
        </>
    );
}

type ResourceActionsProps = {
    items: ActionItem[];
    states: Record<string, RecordActionState>;
    actions: ResourceActionRunner;
    /** How a trigger shows when its action doesn't say. */
    view?: ActionView;
    className?: string;
};

/**
 * Actions that run on no record, as their triggers or in their group's menu, each that `states` shows. An action that
 * the policy denies with `authorizationNotification` shows the denial as a toast, and doesn't run.
 */
export function ResourceActions({ items, states, actions, view = 'button', className }: ResourceActionsProps) {
    const element = useRef<HTMLDivElement>(null);
    const flat = actionsOf(items);
    const running = flat.find(actions.isRunning)?.name;
    const run = (action: Action, trigger: HTMLElement | null) => {
        const denial = states[action.name]?.authorizationNotification;
        if (denial) return void toast({ status: 'danger', title: denial });
        actions.run(action, trigger);
    };
    useActionKeyBindings(flat, states, run, running, element);
    if (items.length === 0) return null;
    return (
        <div ref={element} className={cn('flex items-center justify-end gap-3', className)}>
            {items.map((item, index) =>
                'group' in item ? (
                    <ActionGroupMenu key={index} group={item} states={states} running={running} onRun={run} />
                ) : (
                    states[item.name] && (
                        <ActionTrigger
                            key={item.name}
                            action={item}
                            state={states[item.name]}
                            view={view}
                            running={running === item.name}
                            onRun={(trigger) => run(item, trigger)}
                        />
                    )
                ),
            )}
        </div>
    );
}

/** The records that the export's dialog exports: the selected ones, or every matching record without keys. */
export type ExportSelection = { keys?: string[]; except?: string[]; count?: number };

/** Runs a resource's actions that run on no record, through a page's action runner. */
export type ResourceActionRunner = {
    run: (action: Action, trigger: HTMLElement | null) => void;
    isRunning: (action: Action) => boolean;
    /** Opens the export's dialog for the selected records, as the bulk export does. */
    exportSelection: (selection: ExportSelection) => void;
    /** The import's and the export's dialogs, which the page renders once. */
    dialog: ReactNode;
};

/**
 * The runner of a resource's actions that run on no record: its own run at `{resource}/actions/{name}` through
 * `runner`, and the export's and the import's dialogs. The export's dialog chooses the columns and the kind of file of
 * the records that the list's search, filters, tab and sort select, or of the selected ones. The export is a write, so
 * that no cross-site page can start one: the server sends the browser to a one-time link that downloads the file and
 * leaves the page as it is, or back with a toast when the export is queued or refused.
 */
export function useResourceActions(resource: Resource, runner: ActionRunner): ResourceActionRunner {
    const { panel } = usePage().props;
    const base = `${panel.path}/${resource.slug}`;
    // Whether the import's dialog is open, or `undefined` until it first opens.
    const [importing, setImporting] = useState<boolean>();
    // The records of the export's open dialog, `null` once it closes, or `undefined` until it first opens.
    const [exporting, setExporting] = useState<ExportSelection | null>();
    const actionUrl = (action: Action) => `${base}/actions/${encodeURIComponent(action.name)}`;
    const run = (action: Action, trigger: HTMLElement | null) => {
        switch (builtinName(action)) {
            case 'export':
                setExporting({});
                return;
            case 'import':
                setImporting(true);
                return;
            default:
                runner.run(action, actionUrl(action), trigger);
        }
    };
    const isRunning = (action: Action) => runner.running === actionUrl(action);
    const { importer, exporter } = resource.table;
    const dialog = (
        <>
            {importer && importing !== undefined && (
                <Suspense>
                    <ImportDialog
                        importer={importer}
                        url={`${base}/import`}
                        slug={resource.slug}
                        label={resource.pluralModelLabel}
                        open={importing}
                        onOpenChange={setImporting}
                    />
                </Suspense>
            )}
            {exporter && exporting && (
                <Suspense>
                    <ExportDialog
                        exporter={exporter}
                        url={`${base}/exports`}
                        label={resource.pluralModelLabel}
                        keys={exporting.keys}
                        except={exporting.except}
                        count={exporting.count}
                        open
                        onOpenChange={(open) => !open && setExporting(null)}
                    />
                </Suspense>
            )}
        </>
    );
    return { run, isRunning, exportSelection: setExporting, dialog };
}

/**
 * A page header's `items` as a phone shows them: below `sm`, when three or more show, the first stays a button and the
 * others fold into one "Open actions" menu, rather than each taking a line of its own. From `sm` up, they are as given.
 */
export function useFoldedActions(items: ActionItem[], isShown: (action: Action) => boolean): ActionItem[] {
    const isNarrow = useIsBelow('sm');
    const shown = items.filter((item) => ('group' in item ? actionsOf(item.group).some(isShown) : isShown(item)));
    if (!isNarrow || shown.length < 3) return items;
    return [shown[0], { group: actionsOf(shown.slice(1)) }];
}
