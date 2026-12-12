import {
    breadcrumbItems,
    recordTitle,
    translator,
    type SharedProps,
    type ResourcesViewProps,
    type WithOnceProps,
} from '@halogenhq/core';
import { withHeading } from '@halogenhq/core/heading';
import { lazy } from 'react';
import { Suspense } from '@/components/suspense';
import { HeaderActions } from '@/components/actions/header-actions';
import { DiscussionButton } from '@/components/discussions/discussion-button';
import { ActivitySection } from '@/components/activity-timeline';
import { RecordView } from '@/components/record-view';
import { formWidth } from '@/components/resource-form';
import { RelationManagers } from '@/components/relation-managers/relation-managers';
import { RenderHook } from '@/components/render-hook';
import { SubNavigation } from '@/components/sub-navigation';
import { Widgets } from '@/components/widgets/widget';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import type { LayoutProps } from '@/types';

type Props = WithOnceProps<ResourcesViewProps, 'resource'>;

// Only a user's View page, for an admin who may revoke their AI access, draws it.
const AiAccess = lazy(() => import('@/components/ai-access').then((module) => ({ default: module.AiAccess })));

/**
 * The record's infolist, or its form read-only, above its relation managers, or as the first of their tabs when the
 * resource combines them, beside the record's sub-navigation when it has one. A lazy section of the infolist loads
 * its entries into `lazyEntries` once it shows. Below them, the record's timeline of the panel's activity log loads
 * into `activity` as its section scrolls into view, for a user who may see it, after the AI access of the user whom
 * the record is, for an admin whom the resource's policy lets revoke it.
 */
export default function View({
    resource,
    record,
    optionLabels,
    fileUrls,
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
    const view = (
        <RecordView
            resource={resource}
            record={record}
            optionLabels={optionLabels ?? undefined}
            fileUrls={fileUrls ?? undefined}
            entryUrls={entryUrls}
            lazyEntries={lazyEntries ?? undefined}
        />
    );
    // The managers' tabs follow the record's own tab when the resource combines them.
    const combined = relationManagersCombined === true && relationManagers.length > 0;
    return (
        <SubNavigation items={subNavigation}>
            {/* One column, the record's and its managers', whose edges they share: the content width, or a read-only
                form's own. */}
            <div className={cn('flex flex-col gap-region', !resource.infolist && formWidth(resource.form))}>
                <RenderHook hook="pageHeaderWidgetsBefore" />
                <Widgets widgets={headerWidgets} />
                <RenderHook hook="pageHeaderWidgetsAfter" />
                {!combined && view}
                {relationManagers.length > 0 && (
                    <>
                        <RenderHook hook="relationManagerBefore" />
                        <RelationManagers
                            tabs={relationManagers}
                            resource={resource}
                            record={record}
                            readOnly
                            content={combined ? { label: t('actions.view'), children: view } : undefined}
                        />
                        <RenderHook hook="relationManagerAfter" />
                    </>
                )}
                {aiAccess && (
                    <Suspense fallback={null}>
                        <AiAccess state={aiAccess} />
                    </Suspense>
                )}
                {hasActivity && <ActivitySection url={activityUrl} />}
                <RenderHook hook="pageFooterWidgetsBefore" />
                <Widgets widgets={footerWidgets} />
                <RenderHook hook="pageFooterWidgetsAfter" />
            </div>
        </SubNavigation>
    );
}

View.layout = (props: Props & SharedProps): LayoutProps => {
    const { resource, record, panel, headerActions, actionStates, discussion } = props;
    const t = translator(props);
    const name = recordTitle(resource, record);
    return withHeading(
        {
            title: t('resources.pages.view.title', { title: name }),
            maxContentWidth: resource.maxContentWidth,
            breadcrumbs: [
                ...breadcrumbItems(resource.breadcrumbs),
                { title: resource.navigationLabel, href: `${panel.path}/${resource.slug}` },
                { title: name },
                { title: t('resources.pages.view.breadcrumb') },
            ],
            actions: (
                <>
                    {discussion && <DiscussionButton discussion={discussion} />}
                    <HeaderActions
                        resource={resource}
                        record={record}
                        actions={headerActions}
                        states={actionStates}
                        choice="edit"
                    />
                </>
            ),
        },
        props.heading,
    );
};
