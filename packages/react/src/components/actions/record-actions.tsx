import { recordKey, recordTitle, type ActionGroup, type ActionItem, type ActionView } from '@halogenhq/core';
import { type RecordRunOptions, hasShownAction, recordActionRun, type RowSlots } from '@halogenhq/core/action-items';
import { actionsOf } from '@halogenhq/core/action-run';
import type { ReactNode } from 'react';
import { ActionGroupMenu, MenuItems, type MenuTarget } from '@/components/actions/action-group-menu';
import { ActionTrigger } from '@/components/actions/action-trigger';
import { useActionKeyBindings, type ActionRun } from '@/hooks/use-key-bindings';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

type Props = RecordRunOptions & {
    // For an action that doesn't say its own.
    view: ActionView;
    // Such as `flex-wrap` in a page's header.
    className?: string;
    // A place that is a line of text, as an entry's suffix or a record's card, keeps the triggers that high.
    inline?: boolean;
};

// The built-in Edit and View are links to the record's pages. An action that the policy denies with
// `authorizationNotification` shows the denial as a toast, and doesn't run.
export function RecordActions(props: Props) {
    const { items, view, className, inline } = props;
    const shown = recordActionRun(props, useTranslator(), toast);
    useActionKeyBindings(actionsOf(items), shown);
    return (
        <div className={cn('flex items-center justify-end gap-3', className)}>
            {items.map((item, index) => trigger(item, index, { ...shown, view, inline }))}
        </div>
    );
}

type RowProps = Props & {
    slots: RowSlots;
    // The slots that any row of the page fills, which every row keeps room for, so that they line up.
    reserved: { primary: boolean; menu: boolean };
    // One slot alone, for a card that holds them apart, where nothing lines up and an empty one keeps no room.
    only?: 'primary' | 'menu';
};

// A slot that this row leaves empty, but another row fills, keeps its room (see `rowSlots`).
export function RowActions(props: RowProps) {
    const { view, slots, reserved, inline, only } = props;
    const shown = recordActionRun(props, useTranslator(), toast);
    const title = recordTitle(props.resource, props.record);
    const drawn = { ...shown, view, inline, row: recordKey(props.resource, props.record), title };
    const slot = (item: ActionItem | undefined, isReserved: boolean, render: (item: ActionItem) => ReactNode) => {
        if (!item) return null;
        if (hasShownAction(item, shown.states)) return render(item);
        if (!isReserved || only) return null;
        // An invisible copy of the slot's trigger, which holds its width.
        const placeholder = Object.fromEntries(actionsOf([item]).map((action) => [action.name, {}]));
        return (
            <span className="invisible" aria-hidden>
                {trigger(item, 0, { ...drawn, states: placeholder, running: undefined, run: () => {} })}
            </span>
        );
    };
    return (
        <div className="flex items-center justify-end gap-1">
            {only !== 'menu' && slot(slots.primary, reserved.primary, (item) => trigger(quiet(item), 0, drawn))}
            {only !== 'primary' && slot(slots.menu, reserved.menu, (item) => trigger(item, 1, drawn))}
        </div>
    );
}

// A row's one button has no frame or color, so that a page of them stays quieter than its titles. The action's color
// fills the button that confirms it.
function quiet(item: ActionItem): ActionItem {
    return 'group' in item || item.view ? item : { ...item, view: 'link', size: item.size ?? 'md', color: undefined };
}

type Drawn = ActionRun & {
    view: ActionView;
    inline?: boolean;
    // The key of the table's row that they are on, and the title of its record.
    row?: string;
    title?: string;
};

function trigger(item: ActionItem, index: number, { states, view, running, run, inline, row, title }: Drawn) {
    if ('group' in item)
        return (
            <ActionGroupMenu
                key={index}
                group={item}
                states={states}
                running={running}
                onRun={run}
                inline={inline}
                row={row}
                title={title}
            />
        );
    return (
        states[item.name] && (
            <ActionTrigger
                key={item.name}
                action={item}
                state={states[item.name]}
                view={view}
                running={running === item.name}
                onRun={(element) => run(item, element)}
                inline={inline}
            />
        )
    );
}

// What a menu that a table's rows share shows on the row that opened it.
export function RowMenuItems({
    group,
    trigger,
    ...props
}: RecordRunOptions & { group: ActionGroup; trigger: MenuTarget['trigger'] }) {
    const { states, run, running } = recordActionRun(props, useTranslator(), toast);
    return (
        <MenuItems
            items={group.group}
            states={states}
            running={running}
            onRun={(action) => run(action, trigger.current)}
        />
    );
}
