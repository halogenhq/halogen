import { recordTitle, recordUrl, translator, type SharedProps, type ResourcesEditProps } from '@halogenhq/core';
import { HeaderActions } from '@/components/actions/header-actions';
import { RelationManagers } from '@/components/relation-managers/relation-managers';
import { ResourceForm } from '@/components/resource-form';
import { Widgets } from '@/components/widgets/widget';
import type { LayoutProps } from '@/types';

type Props = ResourcesEditProps;

export default function Edit({
    resource,
    record,
    optionLabels,
    fileUrls,
    entryUrls,
    formActions,
    relationManagers,
    headerWidgets,
    footerWidgets,
}: Props) {
    return (
        <div className="flex flex-col gap-8">
            <Widgets widgets={headerWidgets} />
            <ResourceForm
                resource={resource}
                record={record}
                optionLabels={optionLabels}
                fileUrls={fileUrls}
                entryUrls={entryUrls}
                formActions={formActions}
            />
            {relationManagers.length > 0 && (
                <RelationManagers tabs={relationManagers} resource={resource} record={record} />
            )}
            <Widgets widgets={footerWidgets} />
        </div>
    );
}

Edit.layout = (props: Props & SharedProps): LayoutProps => {
    const { resource, record, panel, headerActions, actionStates, canView } = props;
    const t = translator(props);
    const name = recordTitle(resource, record);
    const list = `${panel.path}/${resource.slug}`;
    return {
        title: t('resources.pages.edit.title', { title: name }),
        maxContentWidth: resource.maxContentWidth,
        breadcrumbs: [
            { title: resource.navigationLabel, href: list },
            { title: name, href: canView ? recordUrl(list, resource, record) : undefined },
            { title: t('resources.pages.edit.breadcrumb') },
        ],
        actions: <HeaderActions resource={resource} record={record} actions={headerActions} states={actionStates} />,
    };
};
