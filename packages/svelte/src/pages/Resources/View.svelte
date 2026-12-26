<script module lang="ts">
    import {
        breadcrumbItems,
        recordTitle,
        translator,
        type ResourcesViewProps,
        type SharedProps,
        type WithOnceProps,
    } from '@halogenhq/core';
    import { withHeading } from '@halogenhq/core/heading';
    import { formPageWidth } from '@halogenhq/core/page-cards';
    import RecordActions from '@/components/record/record-actions.svelte';
    import AppLayout from '@/layouts/app-layout.svelte';
    import type { PageLayout } from '@/types';

    type Props = WithOnceProps<ResourcesViewProps, 'resource'>;

    export const layout = (props: Props & SharedProps): PageLayout => {
        const { resource, record, panel } = props;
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
                    actions,
                },
                props.heading,
            ),
        ];
    };
</script>

<script lang="ts">
    import { untrack, type Snippet } from 'svelte';
    import { preload } from '@/components/form/form-chunks';
    import { RecordView } from '@/components/record-view';
    import RecordExtras from '@/components/record/record-extras.svelte';
    import RecordManagers from '@/components/record/record-managers.svelte';
    import { RenderHook } from '@/components/render-hook';
    import SubNavigation from '@/components/sub-navigation.svelte';
    import { Widgets } from '@/components/widgets/widget';
    import { cn } from '@/lib/cn';
    import { formWidth } from '@/lib/form-width';

    // A lazy section of the infolist loads its entries into `lazyEntries` once it shows, and the record's timeline into
    // `activity` as its section scrolls into view. An admin whom the resource's policy lets revoke it sees the AI access
    // of the user whom the record is.
    let {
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
    }: Props = $props();
    const code = untrack(() => preload((resource.infolist ?? resource.form).components, 'view'));
    // The managers' tabs follow the record's own tab when the resource combines them.
    const combined = $derived(relationManagersCombined === true && relationManagers.length > 0);
</script>

{#snippet actions()}<RecordActions place="view" />{/snippet}

{#snippet view(after?: Snippet)}
    <RecordView
        {resource}
        {record}
        optionLabels={optionLabels ?? undefined}
        fileUrls={fileUrls ?? undefined}
        downloadUrls={downloadUrls ?? undefined}
        {fileDetails}
        {entryUrls}
        lazyEntries={lazyEntries ?? undefined}
        {after}
    />
{/snippet}

{#snippet alone()}{@render view()}{/snippet}

{#snippet rest()}
    <RecordManagers tabs={relationManagers} {resource} {record} readOnly content={combined ? alone : undefined} />
    <RecordExtras {code} {aiAccess} {hasActivity} {activityUrl} />
{/snippet}

<SubNavigation items={subNavigation}>
    <!-- One column, the record's and its managers', whose edges they share: the content width, or a read-only form's
    own. -->
    <div class={cn('flex flex-col gap-3 sm:gap-5', !resource.infolist && formWidth(resource.form))}>
        <RenderHook hook="pageHeaderWidgetsBefore" />
        <Widgets widgets={headerWidgets} />
        <RenderHook hook="pageHeaderWidgetsAfter" />
        {#if combined}{@render rest()}{:else}{@render view(rest)}{/if}
        <RenderHook hook="pageFooterWidgetsBefore" />
        <Widgets widgets={footerWidgets} />
        <RenderHook hook="pageFooterWidgetsAfter" />
    </div>
</SubNavigation>
