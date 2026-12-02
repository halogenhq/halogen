import { usePage } from '@inertiajs/react';
import { useActionRunner } from '@/components/actions/action-runner';
import { RecordActions } from '@/components/actions/record-actions';
import { recordUrl } from '@/lib/record';
import type { ActionItem, RecordActionState, Resource, ResourceRecord } from '@/types';

type Props = {
    resource: Resource;
    record: ResourceRecord;
    /** The page's header actions, such as the edit page's Delete. */
    actions: ActionItem[];
    /** What each is on the record, by name. */
    states: Record<string, RecordActionState>;
};

/** The actions in a record page's header, as buttons, with the modal they open. */
export function HeaderActions({ resource, record, actions, states }: Props) {
    const { panel } = usePage().props;
    const base = `${panel.path}/${resource.slug}`;
    const runner = useActionRunner(resource.slug, base);
    return (
        <>
            <RecordActions
                items={actions}
                states={states}
                resource={resource}
                record={record}
                recordUrl={recordUrl(base, resource, record)}
                runner={runner}
                view="button"
            />
            {runner.modal}
        </>
    );
}
