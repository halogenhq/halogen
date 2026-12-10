import { recordKey, type Action, type RecordModal as Modal, type Resource } from '@halogenhq/core';
import { RECORD_MODAL, recordModalUrl } from '@halogenhq/core/record-modal';
import { router, usePage } from '@inertiajs/react';
import { lazy } from 'react';
import { Suspense } from '@/components/suspense';

/** The relation managers' modal form, which loads once the list opens the modal. */
const RelationManagerForm = lazy(() =>
    import('@/components/relation-managers/relation-manager-form').then((module) => ({
        default: module.RelationManagerForm,
    })),
);

type Props = {
    resource: Resource;
    /** What the modal starts from, the list's `recordModal` prop. */
    modal: Modal;
    /** The resource's Create or Edit action, whose slide-over and width the modal takes. */
    action?: Action;
    /** The props of the list that a save reloads alone. */
    only: string[];
};

/**
 * A simple resource's create or edit modal on its list, the relation managers' modal form under the resource's own
 * URL, which the list's URL opens (`recordModalUrl`): a save reloads the list's records alone. It closes on the
 * client, dropping the modal from the list's URL and its prop.
 */
export function RecordModal({ resource, modal, action, only }: Props) {
    const { props, url } = usePage();
    return (
        <Suspense>
            <RelationManagerForm
                key={modal.record ? recordKey(resource, modal.record) : ''}
                resource={resource}
                managerUrl={`${props.panel.path}/${resource.slug}`}
                record={modal.record ?? undefined}
                optionLabels={modal.optionLabels}
                fileUrls={modal.fileUrls}
                lockedForm={modal.lockedForm ?? undefined}
                only={only}
                action={action}
                onClosed={() =>
                    router.replace({
                        url: recordModalUrl(url),
                        preserveState: true,
                        preserveScroll: true,
                        props: (current) => ({ ...current, [RECORD_MODAL]: null }),
                    })
                }
            />
        </Suspense>
    );
}
