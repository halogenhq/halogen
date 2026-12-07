import type { Action, ActionItem, SharedProps } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { ActionGroupMenu, actionsOf } from '@/components/actions/action-group-menu';
import { useActionRunner } from '@/components/actions/action-runner';
import { ActionTrigger } from '@/components/actions/action-trigger';
import { useFoldedActions } from '@/components/actions/header-actions';
import { useActionKeyBindings } from '@/hooks/use-key-bindings';

/**
 * The actions in the header of a page of the panel, a schema page or a custom page, whatever draws its content: they
 * run on no record at the page's own URL, `{page}/actions/{name}`, as buttons that wrap, folded into a menu on a phone,
 * with the modal they open, and a group's actions in its menu. The server sends only those that the user may see.
 */
export function PageHeaderActions({ actions: items }: { actions: ActionItem[] }) {
    const page = usePage<SharedProps>();
    const url = new URL(page.url, window.location.href).pathname;
    const runner = useActionRunner(url.slice(page.props.panel.path.length + 1), url, undefined, 'page');
    const actions = actionsOf(items);
    const folded = useFoldedActions(items, () => true);
    const states = Object.fromEntries(actions.map((action) => [action.name, {}]));
    const endpoint = (action: Action) => `${url}/actions/${encodeURIComponent(action.name)}`;
    const run = (action: Action, trigger: HTMLElement | null) => runner.run(action, endpoint(action), trigger);
    const running = actions.find((action) => runner.running === endpoint(action))?.name;
    useActionKeyBindings(actions, states, run, running);
    return (
        <div className="flex flex-wrap items-center gap-3">
            {folded.map((item, index) =>
                'group' in item ? (
                    <ActionGroupMenu key={index} group={item} states={states} running={running} onRun={run} />
                ) : (
                    <ActionTrigger
                        key={item.name}
                        action={item}
                        state={{}}
                        view="button"
                        running={running === item.name}
                        onRun={(trigger) => run(item, trigger)}
                    />
                ),
            )}
            {runner.modal}
        </div>
    );
}
