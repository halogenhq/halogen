import { cn } from 'cn';
import { useRef } from 'react';
import { ActionGroupMenu, actionsOf } from '@/components/actions/action-group-menu';
import type { ActionRunner, RunOptions } from '@/components/actions/action-runner';
import { ActionTrigger } from '@/components/actions/action-trigger';
import { builtinName } from '@/components/actions/builtin-actions';
import { useActionKeyBindings } from '@/hooks/use-key-bindings';
import { useTranslator, type Translator } from '@/lib/i18n';
import { recordTitle } from '@/lib/record';
import { toast } from '@/lib/toast';
import type { Action, ActionItem, ActionView, RecordActionState, Resource, ResourceRecord } from '@/types';

type Props = {
    /** The schema's actions, such as the table's `recordActions`. */
    items: ActionItem[];
    /** What each action is on the record, by name. The record doesn't show an action without one. */
    states: Record<string, RecordActionState>;
    resource: Resource;
    record: ResourceRecord;
    /** The record's URL, under which its actions run. */
    recordUrl: string;
    /** The resource's URL, under which the actions that run on no record run, such as a page header's. */
    resourceUrl?: string;
    runner: ActionRunner;
    /** How an action's trigger shows when the action doesn't say. */
    view: ActionView;
    /** Classes beside the row's own, such as `flex-wrap` in a page's header. */
    className?: string;
};

/**
 * A record's actions: each that the record shows, as its trigger or in its group's menu. An action without a modal
 * runs at once, spinning its trigger; one that asks for confirmation or has fields opens its modal first. The built-in
 * Edit and View are links to the record's pages, and the built-in Delete asks to confirm the record's deletion. An action
 * that the policy denies with `authorizationNotification` shows the denial as a toast, and doesn't run.
 */
export function RecordActions({
    items,
    states,
    resource,
    record,
    recordUrl,
    resourceUrl,
    runner,
    view,
    className,
}: Props) {
    const t = useTranslator();
    // An action that shows its page in a modal opens the page's URL; any other runs at its endpoint, the record's or,
    // for one that runs on no record, the resource's.
    const url = (action: Action) =>
        (action.inModal && states[action.name]?.url) ||
        `${action.isResourceAction && resourceUrl ? resourceUrl : recordUrl}/actions/${encodeURIComponent(action.name)}`;
    const run = (action: Action, trigger: HTMLElement | null) => {
        const denial = states[action.name]?.authorizationNotification;
        if (denial) return void toast({ status: 'danger', title: denial });
        runner.run(action, url(action), trigger, wording(action, resource, record, t));
    };
    const actions = actionsOf(items);
    const running = actions.find((action) => runner.running === url(action))?.name;
    const element = useRef<HTMLDivElement>(null);
    useActionKeyBindings(actions, states, run, running, element);

    return (
        <div ref={element} className={cn('flex items-center justify-end gap-3', className)}>
            {items.map((item, index) =>
                'group' in item ? (
                    <ActionGroupMenu key={index} group={item} states={states} running={running} onRun={run} />
                ) : (
                    states[item.name] && (
                        <ActionTrigger
                            key={item.name}
                            action={item}
                            state={states[item.name]}
                            view={view}
                            running={running === item.name}
                            onRun={(trigger) => run(item, trigger)}
                        />
                    )
                ),
            )}
        </div>
    );
}

/** The built-in Delete's modal, which names the record it deletes. */
function wording(action: Action, resource: Resource, record: ResourceRecord, t: Translator): RunOptions {
    if (builtinName(action) !== 'delete') return {};
    return {
        heading: t('table.delete.heading', { title: recordTitle(resource, record) }),
        description: t('table.delete.description', { label: resource.modelLabel }),
    };
}
