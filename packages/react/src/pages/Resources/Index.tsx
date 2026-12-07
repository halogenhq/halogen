import { breadcrumbItems, translator, type SharedProps, type ResourcesIndexProps } from '@halogenhq/core';
import { PlusIcon } from 'lucide-react';
import { useMemo } from 'react';
import { ResourceHeaderActions } from '@/components/actions/header-actions';
import { CreateLink } from '@/components/create-link';
import { DataTable } from '@/components/data-table';
import { SubNavigation } from '@/components/sub-navigation';
import { Widgets, widgetProp } from '@/components/widgets/widget';
import { Button } from '@/components/ui/button';
import type { LayoutProps } from '@/types';

type Props = ResourcesIndexProps;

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
}: Props) {
    // The widgets read the table's query, so each visit that changes it reloads their data with the records.
    const widgetProps = [...headerWidgets, ...footerWidgets].map((widget) => widgetProp(widget.name));
    const resource = useMemo(
        () => (filters ? { ...schema, table: { ...schema.table, filters } } : schema),
        [schema, filters],
    );
    return (
        <SubNavigation items={subNavigation}>
            <div className="flex flex-col gap-6">
                <Widgets widgets={headerWidgets} />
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
                    filterIndicators={filterIndicators}
                    tabCounts={tabCounts}
                    searchCapped={searchCapped}
                    canCreate={canCreate}
                    queryProps={widgetProps}
                />
                <Widgets widgets={footerWidgets} />
            </div>
        </SubNavigation>
    );
}

Index.layout = (props: Props & SharedProps): LayoutProps => {
    const { resource, canCreate, headerActions, actionStates, panel } = props;
    // A nested resource's list is a page of its parent record, under the parent's list and record.
    const parents = breadcrumbItems(resource.breadcrumbs);
    return {
        title: resource.navigationLabel,
        maxContentWidth: resource.maxContentWidth,
        breadcrumbs: parents.length ? [...parents, { title: resource.navigationLabel }] : undefined,
        actions: (
            <div className="flex flex-wrap items-center justify-end gap-3">
                <ResourceHeaderActions resource={resource} actions={headerActions} states={actionStates} />
                {canCreate && (
                    <Button render={<CreateLink href={`${panel.path}/${resource.slug}/create`} />}>
                        <PlusIcon />
                        {translator(props)('resources.actions.new', { label: resource.modelLabel })}
                    </Button>
                )}
            </div>
        ),
    };
};
