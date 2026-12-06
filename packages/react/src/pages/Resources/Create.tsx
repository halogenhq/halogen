import {
    translator,
    type ActionItem,
    type OptionLabels,
    type RecordActionState,
    type Resource,
    type SharedData,
} from '@halogenhq/core';
import { ResourceHeaderActions } from '@/components/actions/header-actions';
import { ResourceForm } from '@/components/resource-form';
import type { LayoutProps } from '@/types';

type Props = {
    resource: Resource;
    /** The labels of the records that the form's relationship selects start with for the user. */
    optionLabels: OptionLabels;
    /** What each of the form's actions that run on the server is for the user. */
    formActions: Record<string, RecordActionState>;
    /** The header's actions, which run on no record, and what each is for the user. */
    headerActions: ActionItem[];
    actionStates: Record<string, RecordActionState>;
};

export default function Create({ resource, optionLabels, formActions }: Props) {
    return <ResourceForm resource={resource} optionLabels={optionLabels} formActions={formActions} />;
}

Create.layout = (props: Props & SharedData): LayoutProps => {
    const { resource, panel, headerActions, actionStates } = props;
    const t = translator(props);
    return {
        // Title case, as Filament's `getTitleCaseModelLabel`: "Create Blog Post".
        title: t('resources.pages.create.title', {
            label: resource.modelLabel.replace(/(^|\s)\S/g, (letter) => letter.toUpperCase()),
        }),
        breadcrumbs: [
            { title: resource.navigationLabel, href: `${panel.path}/${resource.slug}` },
            { title: t('resources.pages.create.breadcrumb') },
        ],
        maxContentWidth: resource.maxContentWidth,
        actions: <ResourceHeaderActions resource={resource} actions={headerActions} states={actionStates} />,
    };
};
