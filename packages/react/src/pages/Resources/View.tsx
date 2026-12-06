import {
    recordTitle,
    translator,
    type ActionItem,
    type RecordActionState,
    type RelationManagerTab,
    type SharedData,
    type Widget,
} from '@halogenhq/core';
import { HeaderActions } from '@/components/actions/header-actions';
import { RecordView, type RecordViewProps } from '@/components/record-view';
import { RelationManagers } from '@/components/relation-managers/relation-managers';
import { Widgets } from '@/components/widgets/widget';
import type { LayoutProps } from '@/types';

type Props = RecordViewProps & {
    /** The header's actions, by default the built-in Edit, and what each is on the record. */
    headerActions: ActionItem[];
    actionStates: Record<string, RecordActionState>;
    /** The tabs of the record's relation managers, which only show the related records here. */
    relationManagers: RelationManagerTab[];
    /** The widgets above and below the record, which read its key. */
    headerWidgets: Widget[];
    footerWidgets: Widget[];
};

/**
 * The record's infolist, or its form read-only, above its relation managers. A lazy section of the infolist loads its
 * entries into `lazyEntries` once it shows.
 */
export default function View({
    resource,
    record,
    optionLabels,
    fileUrls,
    entryUrls,
    lazyEntries,
    relationManagers,
    headerWidgets,
    footerWidgets,
}: Props) {
    return (
        <div className="flex flex-col gap-8">
            <Widgets widgets={headerWidgets} />
            <div className="max-w-2xl rounded-lg border bg-card p-6">
                <RecordView
                    resource={resource}
                    record={record}
                    optionLabels={optionLabels}
                    fileUrls={fileUrls}
                    entryUrls={entryUrls}
                    lazyEntries={lazyEntries}
                />
            </div>
            {relationManagers.length > 0 && (
                <RelationManagers tabs={relationManagers} resource={resource} record={record} readOnly />
            )}
            <Widgets widgets={footerWidgets} />
        </div>
    );
}

View.layout = (props: Props & SharedData): LayoutProps => {
    const { resource, record, panel, headerActions, actionStates } = props;
    const t = translator(props);
    const name = recordTitle(resource, record);
    return {
        title: t('resources.pages.view.title', { title: name }),
        maxContentWidth: resource.maxContentWidth,
        breadcrumbs: [
            { title: resource.navigationLabel, href: `${panel.path}/${resource.slug}` },
            { title: name },
            { title: t('resources.pages.view.breadcrumb') },
        ],
        actions: <HeaderActions resource={resource} record={record} actions={headerActions} states={actionStates} />,
    };
};
