import {
    breadcrumbItems,
    recordTitle,
    recordUrl,
    translator,
    type SharedProps,
    type ResourcesEditProps,
    type WithOnceProps,
} from '@halogenhq/core';
import { withHeading } from '@halogenhq/core/heading';
import { formPageWidth } from '@halogenhq/core/page-cards';
import { DiscussionPlaceholder } from '@/components/discussions/discussion-placeholder';
import { HeaderActions } from '@/components/actions/header-actions';
import { RecordNavigation } from '@/components/record-navigation';
import { RenderHook } from '@/components/render-hook';
import { FileProps, FORM_FILES } from '@/components/files/file-refresh';
import { ResourceForm } from '@/components/form/resource-form';
import { SubNavigation } from '@/components/sub-navigation';
import { TableSkeleton } from '@/components/relation-managers/manager-skeleton';
import { Suspense } from '@/components/suspense';
import { Widgets } from '@/components/widgets/widget';
import AppLayout from '@/layouts/app-layout';
import { cn } from '@/lib/cn';
import { formWidth } from '@/lib/form-width';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';
import type { PageLayout } from '@/types';

const DiscussionButton = lazyExport(chunks.discussionButton, 'DiscussionButton');
const RelationManagers = lazyExport(chunks.relationManagers, 'RelationManagers');

type Props = WithOnceProps<ResourcesEditProps, 'resource'>;

export default function Edit({
    resource,
    record,
    optionLabels,
    fileUrls,
    downloadUrls,
    fileDetails,
    entryUrls,
    formActions,
    relationManagers,
    relationManagersCombined,
    headerWidgets,
    footerWidgets,
    subNavigation,
}: Props) {
    const t = useTranslator();
    const form = (
        <FileProps value={FORM_FILES}>
            <ResourceForm
                resource={resource}
                record={record}
                optionLabels={optionLabels}
                fileUrls={fileUrls}
                downloadUrls={downloadUrls}
                fileDetails={fileDetails}
                entryUrls={entryUrls}
                formActions={formActions}
            />
        </FileProps>
    );
    // The managers' tabs follow the form's own tab when the resource combines them.
    const combined = relationManagersCombined === true && relationManagers.length > 0;
    return (
        <SubNavigation items={subNavigation}>
            {/* One column, the form's and its managers', whose edges they share. */}
            <div className={cn('flex flex-col gap-3 sm:gap-5', formWidth(resource.form))}>
                <RenderHook hook="pageHeaderWidgetsBefore" />
                <Widgets widgets={headerWidgets} />
                <RenderHook hook="pageHeaderWidgetsAfter" />
                {!combined && form}
                {relationManagers.length > 0 && (
                    <>
                        <RenderHook hook="relationManagerBefore" />
                        {/* Until the tabs' code arrives, a combined page shows its own tab alone, and another the first
                            relation's table loading in its place. */}
                        <Suspense fallback={combined ? form : <TableSkeleton label={relationManagers[0].label} />}>
                            <RelationManagers
                                tabs={relationManagers}
                                resource={resource}
                                record={record}
                                content={combined ? { label: t('actions.edit'), children: form } : undefined}
                            />
                        </Suspense>
                        <RenderHook hook="relationManagerAfter" />
                    </>
                )}
                <RenderHook hook="pageFooterWidgetsBefore" />
                <Widgets widgets={footerWidgets} />
                <RenderHook hook="pageFooterWidgetsAfter" />
            </div>
        </SubNavigation>
    );
}

Edit.layout = (props: Props & SharedProps): PageLayout => {
    const { resource, record, panel, headerActions, actionStates, canView, discussion } = props;
    const t = translator(props);
    const name = recordTitle(resource, record);
    const list = `${panel.path}/${resource.slug}`;
    return [
        AppLayout,
        withHeading(
            {
                title: t('resources.pages.edit.title', { title: name }),
                // The breadcrumb and the tab say that it is the edit page.
                heading: name,
                maxContentWidth: resource.maxContentWidth,
                formWidth: formPageWidth(resource.form, 'edit', [
                    props.relationManagers,
                    props.headerWidgets,
                    props.footerWidgets,
                    props.subNavigation,
                ]),
                breadcrumbs: [
                    ...breadcrumbItems(resource.breadcrumbs),
                    { title: resource.navigationLabel, href: list },
                    { title: name, href: canView ? recordUrl(list, resource, record) : undefined },
                    { title: t('resources.pages.edit.breadcrumb') },
                ],
                actions: (
                    <>
                        <HeaderActions
                            resource={resource}
                            record={record}
                            actions={headerActions}
                            states={actionStates}
                            choice="outlined"
                            controls={
                                discussion && (
                                    <Suspense fallback={<DiscussionPlaceholder />}>
                                        <DiscussionButton discussion={discussion} />
                                    </Suspense>
                                )
                            }
                        />
                        <RecordNavigation resource={resource} page="edit" />
                    </>
                ),
            },
            props.heading,
        ),
    ];
};
