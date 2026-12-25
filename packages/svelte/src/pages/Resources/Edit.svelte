<script module lang="ts">
    import {
        breadcrumbItems,
        recordTitle,
        recordUrl,
        translator,
        type ResourcesEditProps,
        type SharedProps,
        type WithOnceProps,
    } from '@halogenhq/core';
    import { withHeading } from '@halogenhq/core/heading';
    import { formPageWidth } from '@halogenhq/core/page-cards';
    import RecordActions from '@/components/record/record-actions.svelte';
    import AppLayout from '@/layouts/app-layout.svelte';
    import type { PageLayout } from '@/types';

    type Props = WithOnceProps<ResourcesEditProps, 'resource'>;

    export const layout = (props: Props & SharedProps): PageLayout => {
        const { resource, record, panel, canView } = props;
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
                    actions,
                },
                props.heading,
            ),
        ];
    };
</script>

<script lang="ts">
    import FileProps from '@/components/files/file-props.svelte';
    import { FORM_FILES } from '@/components/files/file-refresh';
    import { ResourceForm } from '@/components/form/resource-form';
    import RecordManagers from '@/components/record/record-managers.svelte';
    import { RenderHook } from '@/components/render-hook';
    import SubNavigation from '@/components/sub-navigation.svelte';
    import { Widgets } from '@/components/widgets/widget';
    import { cn } from '@/lib/cn';
    import { formWidth } from '@/lib/form-width';

    let {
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
    }: Props = $props();
    // The managers' tabs follow the form's own tab when the resource combines them.
    const combined = $derived(relationManagersCombined === true && relationManagers.length > 0);
</script>

{#snippet actions()}<RecordActions place="edit" />{/snippet}

{#snippet form()}
    <FileProps value={FORM_FILES}>
        <ResourceForm
            {resource}
            {record}
            {optionLabels}
            {fileUrls}
            {downloadUrls}
            {fileDetails}
            {entryUrls}
            {formActions}
        />
    </FileProps>
{/snippet}

<SubNavigation items={subNavigation}>
    <!-- One column, the form's and its managers', whose edges they share. -->
    <div class={cn('flex flex-col gap-3 sm:gap-5', formWidth(resource.form))}>
        <RenderHook hook="pageHeaderWidgetsBefore" />
        <Widgets widgets={headerWidgets} />
        <RenderHook hook="pageHeaderWidgetsAfter" />
        {#if !combined}{@render form()}{/if}
        <RecordManagers tabs={relationManagers} {resource} {record} content={combined ? form : undefined} />
        <RenderHook hook="pageFooterWidgetsBefore" />
        <Widgets widgets={footerWidgets} />
        <RenderHook hook="pageFooterWidgetsAfter" />
    </div>
</SubNavigation>
