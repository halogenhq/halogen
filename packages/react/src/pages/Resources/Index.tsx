import {
    breadcrumbItems,
    recordKey,
    translator,
    type SharedProps,
    type ResourcesIndexProps,
    type WithOnceProps,
} from '@halogenhq/core';
import { withHeading } from '@halogenhq/core/heading';
import { RECORD_MODAL_VISIT, recordModalUrl } from '@halogenhq/core/record-modal';
import { RECORD_PROPS } from '@halogenhq/core/table';
import { Link, usePage } from '@inertiajs/react';
import { PlusIcon } from 'lucide-react';
import { lazy, useMemo } from 'react';
import { Suspense } from '@/components/suspense';
import { actionsOf } from '@/components/actions/action-group-menu';
import { builtinName } from '@/components/actions/builtin-actions';
import { ResourceHeaderActions } from '@/components/actions/header-actions';
import { CreateLink } from '@/components/create-link';
import { DataTable } from '@/components/data-table';
import { RenderHook } from '@/components/render-hook';
import { SubNavigation } from '@/components/sub-navigation';
import { Widgets, widgetProp } from '@/components/widgets/widget';
import { Button } from '@/components/ui/button';
import type { LayoutProps } from '@/types';

type Props = WithOnceProps<ResourcesIndexProps, 'resource'>;

/** A simple resource's create and edit modal, whose form loads once the list opens it. */
const RecordModal = lazy(() => import('@/components/record-modal').then((module) => ({ default: module.RecordModal })));

/**
 * A resource's list: its table, between its widgets, beside its sub-navigation. A simple resource's list creates and
 * edits its records in a modal, which its URL opens, as `?edit=12`: the server sends what the modal starts from with
 * a visit to that URL, and the list's links ask for it alone, through a partial reload of the modal's prop.
 */
export default function Index({
    resource: schema,
    filters,
    records,
    can,
    recordUrls,
    recordActions,
    bulkActions,
    recordVersions,
    groups,
    summaries,
    query,
    filterIndicators,
    tabCounts,
    searchCapped,
    canCreate,
    headerActions,
    actionStates,
    headerWidgets,
    footerWidgets,
    subNavigation,
    simple = false,
    recordModal,
}: Props) {
    const { url } = usePage();
    // The widgets read the table's query, so each visit that changes it reloads their data with the records.
    const widgetProps = [...headerWidgets, ...footerWidgets].map((widget) => widgetProp(widget.name));
    const resource = useMemo(
        () => (filters ? { ...schema, table: { ...schema.table, filters } } : schema),
        [schema, filters],
    );
    const saved = [...RECORD_PROPS, 'tabCounts', ...widgetProps];
    return (
        <SubNavigation items={subNavigation}>
            <div className="flex flex-col gap-region">
                <RenderHook hook="pageHeaderWidgetsBefore" />
                <Widgets widgets={headerWidgets} />
                <RenderHook hook="pageHeaderWidgetsAfter" />
                <RenderHook hook="listRecordsTableBefore" />
                <DataTable
                    resource={resource}
                    records={records}
                    can={can}
                    recordUrls={recordUrls ?? undefined}
                    recordActions={recordActions ?? undefined}
                    bulkActions={bulkActions ?? undefined}
                    recordVersions={recordVersions ?? undefined}
                    toolbarStates={actionStates}
                    headerActions={headerActions}
                    query={query}
                    groups={groups}
                    summaries={summaries}
                    filterIndicators={filterIndicators}
                    tabCounts={tabCounts}
                    searchCapped={searchCapped}
                    canCreate={canCreate}
                    queryProps={widgetProps}
                    editInModal={
                        simple
                            ? {
                                  url: (record) => recordModalUrl(url, recordKey(schema, record)),
                                  only: RECORD_MODAL_VISIT.only,
                              }
                            : undefined
                    }
                />
                <RenderHook hook="listRecordsTableAfter" />
                <RenderHook hook="pageFooterWidgetsBefore" />
                <Widgets widgets={footerWidgets} />
                <RenderHook hook="pageFooterWidgetsAfter" />
            </div>
            {simple && recordModal && (
                <Suspense>
                    <RecordModal
                        resource={schema}
                        modal={recordModal}
                        action={modalAction(schema, recordModal.record ? 'edit' : 'create')}
                        only={saved}
                    />
                </Suspense>
            )}
        </SubNavigation>
    );
}

/** The resource's Create or Edit action, whose slide-over and width its modal takes when it has one. */
function modalAction(resource: Props['resource'], name: 'create' | 'edit') {
    const items = name === 'edit' ? resource.table.recordActions : resource.table.headerActions;
    return actionsOf(items).find((action) => builtinName(action) === name);
}

/** The New button of a simple resource's list, which opens the create modal on the list. */
function CreateInModal({ label }: { label: string }) {
    const { url } = usePage();
    return (
        <Button render={<Link href={recordModalUrl(url, null)} {...RECORD_MODAL_VISIT} />}>
            <PlusIcon />
            {label}
        </Button>
    );
}

Index.layout = (props: Props & SharedProps): LayoutProps => {
    const { resource, canCreate, headerActions, actionStates, panel, heading, simple } = props;
    const label = translator(props)('resources.actions.new', { label: resource.modelLabel });
    // A nested resource's list is a page of its parent record, under the parent's list and record, and a resource of a
    // cluster's under the cluster.
    const parents = breadcrumbItems(resource.breadcrumbs);
    return withHeading(
        {
            title: resource.navigationLabel,
            maxContentWidth: resource.maxContentWidth,
            breadcrumbs: parents.length ? [...parents, { title: resource.navigationLabel }] : undefined,
            actions: (
                <ResourceHeaderActions
                    resource={resource}
                    actions={headerActions}
                    states={actionStates}
                    primary={
                        canCreate &&
                        (simple ? (
                            <CreateInModal label={label} />
                        ) : (
                            <Button render={<CreateLink href={`${panel.path}/${resource.slug}/create`} />}>
                                <PlusIcon />
                                {label}
                            </Button>
                        ))
                    }
                />
            ),
        },
        heading,
    );
};
