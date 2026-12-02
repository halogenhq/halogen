import type { ReactNode } from 'react';
import { ActionGroupMenu } from '@/components/actions/action-group-menu';
import type { ActionRunner } from '@/components/actions/action-runner';
import { ActionTrigger } from '@/components/actions/action-trigger';
import type { Action, ActionGroup, ActionItem, ActionView, RecordActionState } from '@/types';

type Props = {
    /** The schema's actions, such as the table's `recordActions`. */
    items: ActionItem[];
    /** What each action is on the record, by name. The record doesn't show an action without one. */
    states: Record<string, RecordActionState>;
    /** The record's URL, under which its actions run. */
    recordUrl: string;
    runner: ActionRunner;
    /** How an action's trigger shows when the action doesn't say. */
    view: ActionView;
    /**
     * The built-in items, such as Edit and Delete, given the trigger of their menu. They join the last group whose
     * trigger is the default "Open actions" one, or else show in such a menu of their own.
     */
    menuItems?: (trigger: () => HTMLElement | null) => ReactNode;
};

const NO_GROUP: ActionGroup = { group: [] };

/**
 * A record's actions: each that the record shows, as its trigger or in its group's menu. An action without a modal
 * runs at once, spinning its trigger; one that asks for confirmation or has fields opens its modal first.
 */
export function RecordActions({ items, states, recordUrl, runner, view, menuItems }: Props) {
    const url = (action: Action) => `${recordUrl}/actions/${encodeURIComponent(action.name)}`;
    const run = (action: Action, trigger: HTMLElement | null) => runner.run(action, url(action), trigger);
    const running = items
        .flatMap((item) => ('group' in item ? item.group : [item]))
        .find((action) => runner.running === url(action))?.name;
    const menu = items.reduce((last, item, index) => ('group' in item && isDefaultMenu(item) ? index : last), -1);

    return (
        <div className="flex items-center justify-end gap-3">
            {items.map((item, index) =>
                'group' in item ? (
                    <ActionGroupMenu
                        key={index}
                        group={item}
                        actions={item.group.filter((action) => states[action.name])}
                        states={states}
                        running={running}
                        onRun={run}
                        extra={index === menu ? menuItems : undefined}
                    />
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
            {menu === -1 && menuItems && (
                <ActionGroupMenu group={NO_GROUP} actions={[]} states={states} onRun={run} extra={menuItems} />
            )}
        </div>
    );
}

/** Whether a group's trigger is the default "Open actions" icon button, which the built-in items join. */
function isDefaultMenu(group: ActionGroup) {
    return !group.label && !group.icon && !group.view && !group.color && !group.tooltip;
}
