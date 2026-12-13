import {
    recordKey,
    recordUrl,
    type Action,
    type Form,
    type OptionLabels,
    type RelationManagerTable as Table,
    type Resource,
    type ResourceRecord,
} from '@halogenhq/core';
import { recordsTotal } from '@halogenhq/core/table';
import { http, usePage } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';
import { actionsOf } from '@/components/actions/action-group-menu';
import { useActionRunner, type ActionRunner } from '@/components/actions/action-runner';
import { ActionTrigger } from '@/components/actions/action-trigger';
import { builtinName } from '@/components/actions/builtin-actions';
import { useResourceActions } from '@/components/actions/header-actions';
import { DataTable } from '@/components/data-table';
import { RelationManagerForm } from '@/components/relation-managers/relation-manager-form';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

/** The page prop that holds the table of the manager of the relation `name`. */
export function managerProp(name: string) {
    return `relationManager:${name}`;
}

type Props = {
    /** The relation's name, which names the manager's URLs and its table's query string keys. */
    name: string;
    /** The owner record's resource and record. */
    owner: Resource;
    record: ResourceRecord;
    readOnly: boolean;
    /** The manager's heading, when it shows as a section, which shares the row of its header's actions. */
    heading?: ReactNode;
};

/**
 * The manager's create, edit or View modal: a create, or an edit or a view of a record with the labels of its
 * relationships, opened by `action`, whose slide-over and width it takes.
 */
type Opened = {
    action?: Action;
    record?: ResourceRecord;
    optionLabels?: OptionLabels;
    readOnly?: boolean;
    /** The read-only form of a record that the manager's `form_locked` locks. */
    lockedForm?: Form;
};

/**
 * A relation manager's table: the owner's related records in a data table whose state lives under the relation's
 * name in the page's query string, with the header's actions above it, beside the manager's heading when it has one. Create, Edit and View open the manager's form
 * in a modal, View read-only; Attach and Associate open a search of the records to link; Export and Import open their
 * dialogs over the owner's related records, under the manager's URL; a row's Delete, Detach and
 * Dissociate confirm first, and the host's actions open their own modals. The selection's actions run under the
 * manager's URL. Each write comes back to the page with the manager's table alone.
 */
export function RelationManagerTable(props: Props) {
    const table = usePage().props[managerProp(props.name)] as Table | undefined;
    return table ? <ManagerTable {...props} table={table} /> : null;
}

function ManagerTable({ name, owner, record, readOnly, heading, table }: Props & { table: Table }) {
    const { panel } = usePage().props;
    const t = useTranslator();
    const resource = table.resource;
    const url = `${recordUrl(`${panel.path}/${owner.slug}`, owner, record)}/relations/${encodeURIComponent(name)}`;
    const prop = managerProp(name);
    const rowRunner = useActionRunner(resource.slug, url);
    const [opened, setOpened] = useState<Opened | null>(null);
    const relatedUrl = (related: ResourceRecord) => recordUrl(url, resource, related);
    // Every run reloads the manager's table alone.
    const runner: ActionRunner = {
        ...rowRunner,
        run: (action, actionUrl, trigger, options) =>
            rowRunner.run(action, actionUrl, trigger, { ...options, only: [prop] }),
    };

    // Edit and View open the manager's form on the record, which the manager sends as JSON; every other action runs as
    // a record action does, under the related record's URL.
    const open = async (action: Action, related: ResourceRecord, viewing: boolean) => {
        try {
            const response = await http.getClient().request({
                method: 'get',
                url: viewing ? `${relatedUrl(related)}?operation=view` : relatedUrl(related),
                headers: { Accept: 'application/json' },
            });
            setOpened({ ...(JSON.parse(response.data) as Opened), action, readOnly: viewing });
        } catch {
            toast({ title: t('relation_managers.failed'), status: 'danger' });
        }
    };
    const runnerFor = (related: ResourceRecord): ActionRunner => ({
        ...runner,
        run: (action, actionUrl, trigger, options) => {
            const builtin = builtinName(action);
            if (builtin === 'edit' || builtin === 'view') return void open(action, related, builtin === 'view');
            runner.run(action, actionUrl, trigger, options);
        },
    });

    const header = readOnly ? [] : actionsOf(resource.table.headerActions);
    const exchange = useResourceActions(resource, runner, url);
    const total = recordsTotal(table.records, resource.table.countLimit);

    return (
        <div className="flex flex-col gap-3">
            {(heading || header.length > 0) && (
                <div className="flex flex-wrap items-center gap-2">
                    {heading}
                    <div className="ms-auto flex flex-wrap items-center justify-end gap-2">
                        {header.map((action) =>
                            builtinName(action) === 'export' || builtinName(action) === 'import' ? (
                                <ActionTrigger
                                    key={action.name}
                                    action={{ ...action, size: action.size ?? 'md' }}
                                    state={{}}
                                    view="button"
                                    running={false}
                                    onRun={(trigger) =>
                                        builtinName(action) === 'export'
                                            ? exchange.exportSelection({ count: total ?? undefined })
                                            : exchange.run(action, trigger)
                                    }
                                />
                            ) : builtinName(action) === 'create' ? (
                                <ActionTrigger
                                    key={action.name}
                                    action={{ ...action, size: action.size ?? 'md' }}
                                    state={{}}
                                    view="button"
                                    running={false}
                                    modelLabel={resource.modelLabel}
                                    onRun={() => setOpened({ action, optionLabels: table.optionLabels })}
                                />
                            ) : (
                                <LinkAction
                                    key={action.name}
                                    action={action}
                                    slug={resource.slug}
                                    url={url}
                                    prop={prop}
                                />
                            ),
                        )}
                    </div>
                </div>
            )}
            <DataTable
                resource={resource}
                records={table.records}
                can={table.can}
                recordActions={table.recordActions}
                bulkActions={table.bulkActions}
                recordVersions={table.recordVersions ?? undefined}
                query={table.query}
                groups={table.groups}
                summaries={table.summaries}
                embedded={{ namespace: name, prop, recordUrl: relatedUrl, runnerFor, url, runner }}
            />
            {rowRunner.modal}
            {exchange.dialog}
            {opened && (
                <RelationManagerForm
                    key={opened.record ? recordKey(resource, opened.record) : ''}
                    resource={resource}
                    managerUrl={url}
                    record={opened.record}
                    optionLabels={opened.optionLabels}
                    only={[prop]}
                    action={opened.action}
                    readOnly={opened.readOnly}
                    lockedForm={opened.lockedForm}
                    onClosed={() => setOpened(null)}
                />
            )}
        </div>
    );
}

/**
 * A header action that links existing records, Attach or Associate: its modal searches the records to link under the
 * action's own URL, and runs the action on those chosen, which reloads the manager's table, the page prop `prop`.
 */
function LinkAction({ action, slug, url, prop }: { action: Action; slug: string; url: string; prop: string }) {
    const actionUrl = `${url}/actions/${encodeURIComponent(action.name)}`;
    const runner = useActionRunner(slug, actionUrl);
    return (
        <>
            <ActionTrigger
                action={{ ...action, size: action.size ?? 'md' }}
                state={{}}
                view="button"
                running={runner.running === actionUrl}
                onRun={(trigger) => runner.run(action, actionUrl, trigger, { only: [prop] })}
            />
            {runner.modal}
        </>
    );
}
