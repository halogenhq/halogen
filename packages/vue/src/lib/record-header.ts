import type { ActionItem, Discussion, RecordActionState, Resource, ResourceRecord } from '@halogenhq/core';
import { Fragment, h, type VNode } from 'vue';
import { HeaderActions } from '@/components/actions/header-actions';
import DiscussionPlaceholder from '@/components/discussions/discussion-placeholder.vue';
import RecordNavigation from '@/components/record-navigation.vue';
import { lazyPart } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';
import { suspended } from '@/lib/suspended';

const DiscussionButton = lazyPart(chunks.discussionButton);

export const discussionControl = (discussion: Discussion): VNode =>
    suspended(
        () => h(DiscussionButton, { discussion }),
        () => h(DiscussionPlaceholder),
    );

// The header's actions of a record's View or Edit page, with its discussion and the links to its neighbours.
export function recordHeader({
    page,
    resource,
    record,
    headerActions,
    actionStates,
    discussion,
}: {
    page: 'view' | 'edit';
    resource: Resource;
    record: ResourceRecord;
    headerActions: ActionItem[];
    actionStates: Record<string, RecordActionState>;
    discussion?: Discussion | null;
}): VNode {
    return h(Fragment, [
        h(
            HeaderActions,
            {
                resource,
                record,
                actions: headerActions,
                states: actionStates,
                choice: page === 'view' ? 'edit' : 'outlined',
            },
            discussion ? { controls: () => discussionControl(discussion) } : {},
        ),
        h(RecordNavigation, { resource, page }),
    ]);
}
