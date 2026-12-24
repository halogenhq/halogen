import {
    builtinName,
    recordKey,
    recordUrl,
    type Action,
    type Form,
    type OptionLabels,
    type RelationManagerTable as Table,
    type Resource,
    type ResourceRecord,
} from '@halogenhq/core';
import { actionsOf } from '@halogenhq/core/action-run';
import { startingLocale } from '@halogenhq/core/content-locales';
import { recordsTotal } from '@halogenhq/core/table';
import { router, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState, type ReactNode } from 'react';
import { useActionRunner, type ActionRunner } from '@/components/actions/action-runner';
import { ActionTrigger } from '@/components/actions/action-trigger';
import { HeaderActionBar, useResourceActions } from '@/components/actions/header-actions';
import { preload } from '@/components/form/form-chunks';
import { DataTable } from '@/components/table/data-table';
import { managerProp } from '@/components/relation-managers/manager-prop';
import { RelationManagerForm } from '@/components/relation-managers/relation-manager-form';
import { getJson } from '@/lib/http';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

type Props = {
    // Names the manager's URLs and its table's query string keys.
    name: string;
    owner: Resource;
    record: ResourceRecord;
    readOnly: boolean;
    // A section's heading, which shares the row of the header's actions.
    heading?: ReactNode;
};

// The manager's create, edit or view modal, which takes the slide-over and the width of `action`.
type Opened = {
    action?: Action;
    record?: ResourceRecord;
    optionLabels?: OptionLabels;
    readOnly?: boolean;
    // The read-only form of a record that the manager locks.
    lockedForm?: Form;
    // Until the server answers the record, `record` is the table's row.
    status?: 'loading' | 'failed';
    trigger: HTMLElement | null;
};

// The table's state lives under the relation's name in the page's query string, and each write reloads the manager's
// table alone. Without a heading to share their row, the header's actions sit in the table's toolbar beside its search,
// or above it on a narrow list.
export function RelationManagerTable(props: Props) {
    const table = usePage().props[managerProp(props.name)] as Table | undefined;
    return table ? <ManagerTable {...props} table={table} /> : null;
}

function ManagerTable({ name, owner, record, readOnly, heading, table }: Props & { table: Table }) {
    const page = usePage();
    const { panel } = page.props;
    const t = useTranslator();
    const resource = table.resource;
    const url = `${recordUrl(`${panel.path}/${owner.slug}`, owner, record)}/relations/${encodeURIComponent(name)}`;
    const prop = managerProp(name);
    // The translatable columns show the page's content locale, so a switch that leaves the page's props as they are, as
    // the edit form's does, reloads the table in it.
    const shown = startingLocale(resource.table.locales, page.url);
    useEffect(() => {
        if (shown !== null && shown !== table.query.locale) router.reload({ only: [prop] });
    }, [shown, table.query.locale, prop]);
    const rowRunner = useActionRunner({ slug: resource.slug, resourceUrl: url });
    const [opened, setOpened] = useState<Opened | null>(null);
    const relatedUrl = (related: ResourceRecord) => recordUrl(url, resource, related);
    // Every run reloads the manager's table alone.
    const runner: ActionRunner = {
        ...rowRunner,
        run: (action, actionUrl, trigger, options) =>
            rowRunner.run(action, actionUrl, trigger, { ...options, only: [prop] }),
    };

    const reading = useRef<AbortController>(null);
    // Edit and View open the manager's form at once on the row, and fill it with the record that the manager sends as
    // JSON; every other action runs as a record action does, under the related record's URL. The form's controls start
    // loading with the click, as its data.
    const open = async (action: Action, related: ResourceRecord, viewing: boolean, trigger: HTMLElement | null) => {
        void preload(resource.form.components, viewing ? 'view' : 'edit');
        const opening: Opened = { action, record: related, readOnly: viewing, trigger, status: 'loading' };
        const controller = new AbortController();
        reading.current = controller;
        setOpened(opening);
        try {
            const form = await getJson<Pick<Opened, 'record' | 'optionLabels' | 'lockedForm'>>(relatedUrl(related), {
                params: viewing ? { operation: 'view' } : {},
                signal: controller.signal,
            });
            setOpened({ ...opening, ...form, status: undefined });
        } catch {
            if (controller.signal.aborted) return;
            setOpened({ ...opening, status: 'failed' });
            toast({ title: t('relation_managers.failed'), status: 'danger' });
        }
    };
    useEffect(() => () => reading.current?.abort(), []);
    const runnerFor = (related: ResourceRecord): ActionRunner => ({
        ...runner,
        run: (action, actionUrl, trigger, options) => {
            const builtin = builtinName(action);
            if (builtin === 'edit' || builtin === 'view') {
                return void open(action, related, builtin === 'view', trigger);
            }
            runner.run(action, actionUrl, trigger, options);
        },
    });

    const header = readOnly ? [] : resource.table.headerActions;
    const exchange = useResourceActions(resource, runner, url);
    const total = recordsTotal(table.records, resource.table.countLimit);
    const create = header.find((item): item is Action => !('group' in item) && builtinName(item) === 'create');
    // Attach, Associate and the host's actions run under `{manager}/actions/{name}`, as a list's header actions do
    // under the resource's.
    const run = (action: Action, trigger: HTMLElement | null) => {
        const builtin = builtinName(action);
        if (builtin === 'create') return void setOpened({ action, optionLabels: table.optionLabels, trigger });
        if (builtin === 'export') return void exchange.exportSelection({ action, count: total ?? undefined });
        exchange.run(action, trigger);
    };
    const actions = header.length > 0 && (
        <HeaderActionBar
            items={header.filter((item) => item !== create)}
            states={Object.fromEntries(actionsOf(header).map((action) => [action.name, {}]))}
            running={actionsOf(header).find(exchange.isRunning)?.name}
            run={run}
            choice="none"
            primary={
                create && (
                    <ActionTrigger
                        action={{ ...create, size: create.size ?? 'md', color: create.color ?? 'primary' }}
                        state={{}}
                        view="button"
                        running={false}
                        modelLabel={resource.modelLabel}
                        onRun={(trigger) => run(create, trigger)}
                    />
                )
            }
            label={t('table.actions.label')}
            className="flex-1 justify-end"
        />
    );

    return (
        <div className="flex flex-col gap-3">
            {heading && (
                <div className="flex items-center gap-2">
                    {heading}
                    {actions}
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
                filterForms={table.filterForms}
                groups={table.groups}
                summaries={table.summaries}
                embedded={{
                    namespace: name,
                    prop,
                    recordUrl: relatedUrl,
                    runnerFor,
                    url,
                    runner,
                    actions: heading ? undefined : actions || undefined,
                }}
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
                    status={opened.status}
                    finalFocus={() => (opened.trigger?.isConnected ? opened.trigger : null)}
                    onClosed={() => {
                        reading.current?.abort();
                        setOpened(null);
                    }}
                />
            )}
        </div>
    );
}
