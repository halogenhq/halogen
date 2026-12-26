import {
    breadcrumbItems,
    recordTitle,
    translator,
    type SharedProps,
    type ResourcesViewProps,
    type WithOnceProps,
} from '@halogenhq/core';
import { withHeading } from '@halogenhq/core/heading';
import { formPageWidth } from '@halogenhq/core/page-cards';
import { use, useState, type ReactNode } from 'react';
import { DiscussionPlaceholder } from '@/components/discussions/discussion-placeholder';
import { TableSkeleton } from '@/components/relation-managers/manager-skeleton';
import { BrowserSuspense, Suspense } from '@/components/suspense';
import { chunks, preload } from '@/components/form/form-chunks';
import { HeaderActions } from '@/components/actions/header-actions';
import { ActivitySection } from '@/components/activity-timeline';
import { RecordView } from '@/components/record-view';
import { RecordNavigation } from '@/components/record-navigation';
import { RenderHook } from '@/components/render-hook';
import { SubNavigation } from '@/components/sub-navigation';
import { Widgets } from '@/components/widgets/widget';
import AppLayout from '@/layouts/app-layout';
import { cn } from '@/lib/cn';
import { formWidth } from '@/lib/form-width';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { chunks as pageChunks } from '@/lib/page-chunks';
import type { PageLayout } from '@/types';

type Props = WithOnceProps<ResourcesViewProps, 'resource'>;

// Only a user's View page, for an admin who may revoke their AI access, draws it.
const AiAccess = lazyExport(chunks.AiAccess, 'AiAccess');
const DiscussionButton = lazyExport(pageChunks.discussionButton, 'DiscussionButton');
const RelationManagers = lazyExport(pageChunks.relationManagers, 'RelationManagers');

// A lazy section of the infolist loads its entries into `lazyEntries` once it shows, and the record's timeline into
// `activity` as its section scrolls into view. An admin whom the resource's policy lets revoke it sees the AI access of
// the user whom the record is.
export default function View({
    resource,
    record,
    optionLabels,
    fileUrls,
    downloadUrls,
    fileDetails,
    entryUrls,
    lazyEntries,
    relationManagers,
    relationManagersCombined,
    headerWidgets,
    footerWidgets,
    subNavigation,
    hasActivity,
    activityUrl,
    aiAccess,
}: Props) {
    const t = useTranslator();
    const [code] = useState(() => preload((resource.infolist ?? resource.form).components, 'view'));
    // The managers' tabs follow the record's own tab when the resource combines them.
    const combined = relationManagersCombined === true && relationManagers.length > 0;
    const managers = (content?: ReactNode) =>
        relationManagers.length > 0 && (
            <>
                <RenderHook hook="relationManagerBefore" />
                {/* Until the tabs' code arrives, a combined page shows its own tab alone, and another the first relation's
                    table loading in its place. */}
                <Suspense fallback={content ?? <TableSkeleton label={relationManagers[0].label} />}>
                    <RelationManagers
                        tabs={relationManagers}
                        resource={resource}
                        record={record}
                        readOnly
                        content={content ? { label: t('actions.view'), children: content } : undefined}
                    />
                </Suspense>
                <RenderHook hook="relationManagerAfter" />
            </>
        );
    const activity = (aiAccess || hasActivity) && (
        <BrowserSuspense fallback={null}>
            <After code={code}>
                {aiAccess && <AiAccess state={aiAccess} />}
                {hasActivity && <ActivitySection url={activityUrl} />}
            </After>
        </BrowserSuspense>
    );
    const view = (after?: ReactNode) => (
        <RecordView
            resource={resource}
            record={record}
            optionLabels={optionLabels ?? undefined}
            fileUrls={fileUrls ?? undefined}
            downloadUrls={downloadUrls ?? undefined}
            fileDetails={fileDetails}
            entryUrls={entryUrls}
            lazyEntries={lazyEntries ?? undefined}
            after={after}
        />
    );
    return (
        <SubNavigation items={subNavigation}>
            {/* One column, the record's and its managers', whose edges they share: the content width, or a read-only
                form's own. */}
            <div className={cn('flex flex-col gap-3 sm:gap-5', !resource.infolist && formWidth(resource.form))}>
                <RenderHook hook="pageHeaderWidgetsBefore" />
                <Widgets widgets={headerWidgets} />
                <RenderHook hook="pageHeaderWidgetsAfter" />
                {combined ? (
                    <>
                        {managers(view())}
                        {activity}
                    </>
                ) : (
                    view(
                        <>
                            {managers()}
                            {activity}
                        </>,
                    )
                )}
                <RenderHook hook="pageFooterWidgetsBefore" />
                <Widgets widgets={footerWidgets} />
                <RenderHook hook="pageFooterWidgetsAfter" />
            </div>
        </SubNavigation>
    );
}

// What follows the record waits for the code that draws it, which would push it down the page as it lands.
function After({ code, children }: { code: Promise<unknown>; children: ReactNode }) {
    use(code);
    return children;
}

View.layout = (props: Props & SharedProps): PageLayout => {
    const { resource, record, panel, headerActions, actionStates, discussion } = props;
    const t = translator(props);
    const name = recordTitle(resource, record);
    return [
        AppLayout,
        withHeading(
            {
                title: name,
                maxContentWidth: resource.maxContentWidth,
                formWidth: formPageWidth(resource.form, 'view', [
                    resource.infolist,
                    props.relationManagers,
                    props.headerWidgets,
                    props.footerWidgets,
                    props.subNavigation,
                    props.hasActivity,
                    props.aiAccess,
                ]),
                breadcrumbs: [
                    ...breadcrumbItems(resource.breadcrumbs),
                    { title: resource.navigationLabel, href: `${panel.path}/${resource.slug}` },
                    { title: name },
                    { title: t('resources.pages.view.breadcrumb') },
                ],
                actions: (
                    <>
                        <HeaderActions
                            resource={resource}
                            record={record}
                            actions={headerActions}
                            states={actionStates}
                            choice="edit"
                            controls={
                                discussion && (
                                    <Suspense fallback={<DiscussionPlaceholder />}>
                                        <DiscussionButton discussion={discussion} />
                                    </Suspense>
                                )
                            }
                        />
                        <RecordNavigation resource={resource} page="view" />
                    </>
                ),
            },
            props.heading,
        ),
    ];
};
