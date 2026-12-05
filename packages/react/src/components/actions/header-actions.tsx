import { usePage } from '@inertiajs/react';
import { actionsOf } from '@/components/actions/action-group-menu';
import { useActionRunner } from '@/components/actions/action-runner';
import { RecordActions } from '@/components/actions/record-actions';
import { useIsMobile } from '@/hooks/use-mobile';
import { recordUrl } from '@/lib/record';
import type { Action, ActionItem, RecordActionState, Resource, ResourceRecord } from '@/types';

type Props = {
    resource: Resource;
    record: ResourceRecord;
    /** The page's header actions, such as the edit page's Delete. */
    actions: ActionItem[];
    /** What each is on the record, by name. */
    states: Record<string, RecordActionState>;
};

/**
 * The actions in a record page's header, as buttons that wrap, with the modal they open, which the page's address may
 * name as a deep link.
 */
export function HeaderActions({ resource, record, actions, states }: Props) {
    const { panel } = usePage().props;
    const base = `${panel.path}/${resource.slug}`;
    const runner = useActionRunner(resource.slug, base, actions);
    const items = useFoldedActions(actions, (action) => !!states[action.name]);
    return (
        <>
            <RecordActions
                items={items}
                states={states}
                resource={resource}
                record={record}
                recordUrl={recordUrl(base, resource, record)}
                runner={runner}
                view="button"
                className="flex-wrap"
            />
            {runner.modal}
        </>
    );
}

/**
 * A page header's `items` as a phone shows them: below `sm`, when three or more show, the first stays a button and the
 * others fold into one "Open actions" menu, rather than each taking a line of its own. From `sm` up, they are as given.
 */
export function useFoldedActions(items: ActionItem[], isShown: (action: Action) => boolean): ActionItem[] {
    const isNarrow = useIsMobile('sm');
    const shown = items.filter((item) => ('group' in item ? actionsOf(item.group).some(isShown) : isShown(item)));
    if (!isNarrow || shown.length < 3) return items;
    return [shown[0], { group: actionsOf(shown.slice(1)) }];
}
