import { router } from '@inertiajs/react';
import { lazy, Suspense, useState, type ReactNode } from 'react';
import { ActionGroupMenu } from '@/components/actions/action-group-menu';
import { ActionTrigger } from '@/components/actions/action-trigger';
import { resourceCacheTag } from '@/lib/cache-tags';
import type { Action, ActionGroup, ActionItem, ActionView, RecordActionState } from '@/types';

// Loaded when a modal first opens, since it brings the form renderer and its fields, which a list doesn't show.
const ActionModal = lazy(() =>
    import('@/components/actions/action-modal').then((module) => ({ default: module.ActionModal })),
);

type Props = {
    /** The schema's actions, such as the table's `recordActions`. */
    items: ActionItem[];
    /** What each action is on the record, by name. The record doesn't show an action without one. */
    states: Record<string, RecordActionState>;
    /** The record's URL, under which its actions run. */
    recordUrl: string;
    /** The resource's URL, under which the modals' relationship selects search their options. */
    resourceUrl: string;
    slug: string;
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
 * runs at once, spinning its trigger; one that asks for confirmation or has fields opens its modal first. A run
 * invalidates the resource's cached pages, and the server's toast tells how it went.
 */
export function RecordActions({ items, states, recordUrl, resourceUrl, slug, view, menuItems }: Props) {
    const [modal, setModal] = useState<{ action: Action; trigger: HTMLElement | null } | null>(null);
    const [open, setOpen] = useState(false);
    const [running, setRunning] = useState<string | null>(null);
    const runUrl = (action: Action) => `${recordUrl}/actions/${encodeURIComponent(action.name)}`;
    const run = (action: Action, trigger: HTMLElement | null) => {
        if (action.requiresConfirmation || action.schema?.length) {
            setModal({ action, trigger });
            setOpen(true);
            return;
        }
        router.post(
            runUrl(action),
            {},
            {
                preserveScroll: true,
                invalidateCacheTags: resourceCacheTag(slug),
                onStart: () => setRunning(action.name),
                onFinish: () => setRunning(null),
            },
        );
    };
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
                <ActionGroupMenu
                    group={NO_GROUP}
                    actions={[]}
                    states={states}
                    running={null}
                    onRun={run}
                    extra={menuItems}
                />
            )}
            {modal && (
                <Suspense>
                    <ActionModal
                        action={modal.action}
                        url={runUrl(modal.action)}
                        resourceUrl={resourceUrl}
                        slug={slug}
                        open={open}
                        onOpenChange={setOpen}
                        // A menu item that opened the modal is gone by then, so the focus returns to the menu's
                        // trigger.
                        finalFocus={() => (modal.trigger?.isConnected ? modal.trigger : false)}
                    />
                </Suspense>
            )}
        </div>
    );
}

/** Whether a group's trigger is the default "Open actions" icon button, which the built-in items join. */
function isDefaultMenu(group: ActionGroup) {
    return !group.label && !group.icon && !group.view && !group.color && !group.tooltip;
}
