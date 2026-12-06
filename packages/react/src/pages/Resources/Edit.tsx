import {
    recordTitle,
    recordUrl,
    translator,
    type ActionItem,
    type FileUrls,
    type OptionLabels,
    type RecordActionState,
    type RelationManagerTab,
    type Resource,
    type ResourceRecord,
    type SharedData,
    type Widget,
} from '@halogenhq/core';
import { HeaderActions } from '@/components/actions/header-actions';
import { RelationManagers } from '@/components/relation-managers/relation-managers';
import { ResourceForm } from '@/components/resource-form';
import { Widgets } from '@/components/widgets/widget';
import type { LayoutProps } from '@/types';

type Props = {
    resource: Resource;
    record: ResourceRecord;
    optionLabels: OptionLabels;
    /** The URLs of the files that the record's file fields hold, by field and then by path. */
    fileUrls: FileUrls;
    /** The URLs that the record's entries link to, by name. */
    entryUrls: Record<string, string>;
    /** The header's actions, by default the built-in View and Delete, and what each is on the record. */
    headerActions: ActionItem[];
    actionStates: Record<string, RecordActionState>;
    /** What each of the form's actions that run on the server is on the record. */
    formActions: Record<string, RecordActionState>;
    /** Whether the user may open the record's View page, which its breadcrumb then links to. */
    canView: boolean;
    /** The tabs of the record's relation managers, under the form. */
    relationManagers: RelationManagerTab[];
    /** The widgets above and below the form, which read the record's key. */
    headerWidgets: Widget[];
    footerWidgets: Widget[];
};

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

Edit.layout = (props: Props & SharedData): LayoutProps => {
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
