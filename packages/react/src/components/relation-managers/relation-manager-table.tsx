import {
    recordKey,
    recordUrl,
    type Action,
    type OptionLabels,
    type RelationManagerTable as Table,
    type Resource,
    type ResourceRecord,
} from '@halogenhq/core';
import { http, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { actionsOf } from '@/components/actions/action-group-menu';
import { useActionRunner, type ActionRunner } from '@/components/actions/action-runner';
import { ActionTrigger } from '@/components/actions/action-trigger';
import { builtinName } from '@/components/actions/builtin-actions';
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
};

/** The manager's create or edit modal: a create, or an edit of a record with the labels of its relationships. */
type Opened = { record?: ResourceRecord; optionLabels?: OptionLabels };

/**
 * A relation manager's table: the owner's related records in a data table whose state lives under the relation's
 * name in the page's query string, with the header's actions above it. Create and Edit open the manager's form in a
 * modal; Attach and Associate open a search of the records to link; a row's Delete, Detach and Dissociate confirm
 * first. Each write comes back to the page with the manager's table alone.
 */
export function RelationManagerTable(props: Props) {
    const table = usePage().props[managerProp(props.name)] as Table | undefined;
    return table ? <ManagerTable {...props} table={table} /> : null;
}

function ManagerTable({ name, owner, record, readOnly, table }: Props & { table: Table }) {
    const { panel } = usePage().props;
    const t = useTranslator();
    const resource = table.resource;
    const url = `${recordUrl(`${panel.path}/${owner.slug}`, owner, record)}/relations/${encodeURIComponent(name)}`;
    const prop = managerProp(name);
    const rowRunner = useActionRunner(resource.slug, url);
    const [opened, setOpened] = useState<Opened | null>(null);
    const relatedUrl = (related: ResourceRecord) => recordUrl(url, resource, related);

    // Edit opens the manager's form on the record, which the manager sends as JSON; every other action runs as a
    // record action does, under the related record's URL.
    const edit = async (related: ResourceRecord) => {
        try {
            const response = await http.getClient().request({
                method: 'get',
                url: relatedUrl(related),
                headers: { Accept: 'application/json' },
            });
            setOpened(JSON.parse(response.data) as Opened);
        } catch {
            toast({ title: t('relation_managers.failed'), status: 'danger' });
        }
    };
    const runnerFor = (related: ResourceRecord): ActionRunner => ({
        ...rowRunner,
        run: (action, actionUrl, trigger, options) =>
            builtinName(action) === 'edit'
                ? void edit(related)
                : rowRunner.run(action, actionUrl, trigger, { ...options, only: [prop] }),
    });

    const header = actionsOf(resource.table.headerActions);

    return (
        <div className="flex flex-col gap-3">
            {!readOnly && header.length > 0 && (
                <div className="flex flex-wrap items-center justify-end gap-2">
                    {header.map((action) =>
                        builtinName(action) === 'create' ? (
                            <ActionTrigger
                                key={action.name}
                                action={action}
                                state={{}}
                                view="button"
                                running={false}
                                onRun={() => setOpened({ optionLabels: table.optionLabels })}
                            />
                        ) : (
                            <LinkAction key={action.name} action={action} slug={resource.slug} url={url} prop={prop} />
                        ),
                    )}
                </div>
            )}
            <DataTable
                resource={resource}
                records={table.records}
                can={table.can}
                recordActions={table.recordActions}
                query={table.query}
                embedded={{ namespace: name, prop, recordUrl: relatedUrl, runnerFor }}
            />
            {rowRunner.modal}
            {opened && (
                <RelationManagerForm
                    key={opened.record ? recordKey(resource, opened.record) : ''}
                    resource={resource}
                    managerUrl={url}
                    record={opened.record}
                    optionLabels={opened.optionLabels}
                    prop={prop}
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
                action={action}
                state={{}}
                view="button"
                running={runner.running === actionUrl}
                onRun={(trigger) => runner.run(action, actionUrl, trigger, { only: [prop] })}
            />
            {runner.modal}
        </>
    );
}
