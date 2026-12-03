import { usePage } from '@inertiajs/react';
import { HeaderActions } from '@/components/actions/header-actions';
import { FormRenderer } from '@/components/form-renderer';
import { RelationManagers } from '@/components/relation-managers/relation-managers';
import { useFormStore } from '@/lib/form-store';
import { translator } from '@/lib/i18n';
import { recordTitle } from '@/lib/record';
import type {
    ActionItem,
    FileUrls,
    LayoutProps,
    OptionLabels,
    RecordActionState,
    RelationManagerTab,
    Resource,
    ResourceRecord,
    SharedData,
} from '@/types';

type Props = {
    resource: Resource;
    record: ResourceRecord;
    optionLabels: OptionLabels;
    /** The URLs of the files that the record's file fields hold, by field and then by path. */
    fileUrls: FileUrls;
    /** The header's actions, the built-in Edit, and what each is on the record. */
    headerActions: ActionItem[];
    actionStates: Record<string, RecordActionState>;
    /** The tabs of the record's relation managers, which only show the related records here. */
    relationManagers: RelationManagerTab[];
};

/** The record's form, read-only: every field shows its value, disabled, and nothing submits. */
export default function View({ resource, record, optionLabels, fileUrls, relationManagers }: Props) {
    const { panel } = usePage().props;
    const store = useFormStore(resource.form.components, 'view', record);
    return (
        <div className="flex flex-col gap-8">
            <div className="max-w-2xl rounded-lg border bg-card p-6">
                <FormRenderer
                    store={store}
                    resourceUrl={`${panel.path}/${resource.slug}`}
                    optionLabels={optionLabels}
                    columns={resource.form.columns}
                    files={{ resource: resource.slug, urls: fileUrls }}
                />
            </div>
            {relationManagers.length > 0 && (
                <RelationManagers tabs={relationManagers} resource={resource} record={record} readOnly />
            )}
        </div>
    );
}

View.layout = (props: Props & SharedData): LayoutProps => {
    const { resource, record, panel, headerActions, actionStates } = props;
    const t = translator(props);
    const name = recordTitle(resource, record);
    return {
        title: t('resources.pages.view.title', { title: name }),
        breadcrumbs: [
            { title: resource.navigationLabel, href: `${panel.path}/${resource.slug}` },
            { title: name },
            { title: t('resources.pages.view.breadcrumb') },
        ],
        actions: <HeaderActions resource={resource} record={record} actions={headerActions} states={actionStates} />,
    };
};
