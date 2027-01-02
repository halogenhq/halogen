import {
    builtinName,
    listOf,
    recordKey,
    recordUrl,
    type Action,
    type FileDetailsByPath,
    type FileUrls,
    type Form,
    type OptionLabels,
    type RecordView,
    type RelationManagerTable as Table,
    type Resource,
    type ResourceRecord,
    managerProp,
} from '@halogenhq/core';
import { managerHeaderRun, recordActionRun } from '@halogenhq/core/action-items';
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
import { RelationManagerForm } from '@/components/relation-managers/relation-manager-form';
import { getJson } from '@/lib/http';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

type Props = {
    // Names the manager's URLs and its table's query string keys.
    name: string;
    owner: Resource;
    record: ResourceRecord;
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
    // The related record as its View page shows it, in place of the manager's form.
    view?: RecordView;
    // Of the record's files.
    fileUrls?: FileUrls;
    downloadUrls?: FileUrls;
    fileDetails?: FileDetailsByPath;
    // Until the server answers the record, `record` is the table's row.
    status?: 'loading' | 'failed';
    trigger: HTMLElement | null;
};

// The table's state lives under the relation's name in the page's query string, and each write reloads the manager's
// table alone. The heading and the header's actions open the table's card. Without a heading, the actions sit in its
// toolbar beside the search, or above it on a narrow list.
export function RelationManagerTable(props: Props) {
    const table = usePage().props[managerProp(props.name)] as Table | undefined;
    return table ? <ManagerTable {...props} table={table} /> : null;
}

function ManagerTable({ name, owner, record, heading, table }: Props & { table: Table }) {
    const page = usePage();
    const { panel } = page.props;
    const t = useTranslator();
    const resource = table.resource;
    const ownersUrl = `${panel.path}/${owner.slug}`;
    const ownerUrl = recordUrl(ownersUrl, owner, record);
    const url = `${ownerUrl}/relations/${encodeURIComponent(name)}`;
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
            const answer = await getJson<
                RecordView | Omit<Opened, 'action' | 'readOnly' | 'status' | 'trigger' | 'view'>
            >(relatedUrl(related), {
                params: viewing ? { operation: 'view' } : {},
                signal: controller.signal,
            });
            setOpened({ ...opening, ...('resource' in answer ? { view: answer } : answer), status: undefined });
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

    const header = resource.table.headerActions;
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
    // An action of the owner may change anything on its page, which the run reloads whole.
    const ownerRunner = useActionRunner({
        slug: owner.slug,
        resourceUrl: ownersUrl,
        uploads: { resource: owner.slug },
    });
    const owned = recordActionRun(
        {
            items: header,
            states: table.headerActionStates ?? {},
            resource: owner,
            record,
            recordUrl: ownerUrl,
            list: listOf(page.url),
            resourceUrl: ownersUrl,
            runner: ownerRunner,
        },
        t,
        toast,
    );
    const bar = managerHeaderRun(actionsOf(header), owned, {
        run,
        running: actionsOf(header).find(exchange.isRunning)?.name,
    });
    const actions = header.length > 0 && (
        <HeaderActionBar
            items={header.filter((item) => item !== create)}
            {...bar}
            choice="none"
            primary={
                create && (
                    <ActionTrigger
                        action={{
                            ...create,
                            size: create.size ?? 'md',
                            // Under a record, the page's own action is the filled one.
                            color: create.color ?? (heading ? undefined : 'primary'),
                            outlined: create.outlined ?? !!heading,
                        }}
                        state={{}}
                        view="button"
                        running={false}
                        modelLabel={resource.modelLabel}
                        onRun={(trigger) => run(create, trigger)}
                    />
                )
            }
            label={t('table.actions.label')}
            className={
                heading && create
                    ? 'max-sm:basis-full sm:flex-1 sm:justify-end'
                    : 'min-w-9 flex-1 justify-end pointer-coarse:min-w-11'
            }
        />
    );

    return (
        <>
            <DataTable
                resource={resource}
                records={table.records}
                can={table.can}
                recordActions={table.recordActions}
                recordUrls={table.recordUrls}
                bulkActions={table.bulkActions}
                recordVersions={table.recordVersions ?? undefined}
                query={table.query}
                filterForms={table.filterForms}
                filterIndicators={table.filterIndicators}
                groups={table.groups}
                summaries={table.summaries}
                embedded={{
                    namespace: name,
                    prop,
                    rows: 'action',
                    recordUrl: relatedUrl,
                    runnerFor,
                    url,
                    runner,
                    isCard: true,
                    actionsAbove: !!create,
                    header: heading && (
                        <div className="flex flex-wrap items-center gap-x-4 gap-y-3">
                            {heading}
                            {actions}
                        </div>
                    ),
                    actions: heading ? undefined : actions || undefined,
                }}
            />
            {rowRunner.modal}
            {ownerRunner.modal}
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
                    view={opened.view}
                    fileUrls={opened.fileUrls}
                    downloadUrls={opened.downloadUrls}
                    fileDetails={opened.fileDetails}
                    status={opened.status}
                    finalFocus={() => (opened.trigger?.isConnected ? opened.trigger : null)}
                    onClosed={() => {
                        reading.current?.abort();
                        setOpened(null);
                    }}
                />
            )}
        </>
    );
}
