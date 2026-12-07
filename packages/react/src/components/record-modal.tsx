import { RECORD_MODAL, recordKey, withoutRecordModal, type RecordModal as Modal, type Resource } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { actionsOf } from '@/components/actions/action-group-menu';
import { builtinName } from '@/components/actions/builtin-actions';
import { RelationManagerForm } from '@/components/relation-managers/relation-manager-form';

type Props = {
    resource: Resource;
    /** What the modal starts from, the list's `recordModal` prop. */
    modal: Modal;
    /** The props of the list that a save reloads alone. */
    only: string[];
};

/**
 * A simple resource's create or edit modal on its list, the relation managers' modal form under the resource's own
 * URL, which the list's URL opens (`recordModalUrl`): a save reloads the list's records alone, and the modal takes the
 * slide-over and width of the resource's Create or Edit action when it has one. It closes on the client, dropping the
 * modal from the list's URL and its prop.
 */
export function RecordModal({ resource, modal, only }: Props) {
    const { props, url } = usePage();
    const name = modal.record ? 'edit' : 'create';
    const actions = actionsOf(modal.record ? resource.table.recordActions : resource.table.headerActions);
    return (
        <RelationManagerForm
            key={modal.record ? recordKey(resource, modal.record) : ''}
            resource={resource}
            managerUrl={`${props.panel.path}/${resource.slug}`}
            record={modal.record ?? undefined}
            optionLabels={modal.optionLabels}
            fileUrls={modal.fileUrls}
            lockedForm={modal.lockedForm ?? undefined}
            only={only}
            action={actions.find((action) => builtinName(action) === name)}
            onClosed={() =>
                router.replace({
                    url: withoutRecordModal(url),
                    preserveState: true,
                    preserveScroll: true,
                    props: (current) => ({ ...current, [RECORD_MODAL]: null }),
                })
            }
        />
    );
}
