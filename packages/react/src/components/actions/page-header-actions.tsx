import type { Action, ActionItem, RecordActionState } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { actionsOf } from '@/components/actions/action-group-menu';
import { useActionRunner } from '@/components/actions/action-runner';
import { HeaderActionBar } from '@/components/actions/header-actions';
import { useActionKeyBindings } from '@/hooks/use-key-bindings';
import { toast } from '@/lib/toast';

/**
 * The actions in the header of a page of the panel, a schema page, a custom page or a dashboard, whatever draws its
 * content: they run on no record at the page's own URL, `{page}/actions/{name}`, laid out as every page header lays its
 * actions out (see `HeaderActionBar`), with the modal they open. The server sends only those that the user may see, with
 * what each is for them: one that `authorizationNotification` denies shows the denial as a toast, and doesn't run.
 */
export function PageHeaderActions({
    actions: items,
    states,
}: {
    actions: ActionItem[];
    states: Record<string, RecordActionState>;
}) {
    const page = usePage();
    const url = new URL(page.url, window.location.href).pathname;
    const runner = useActionRunner(url.slice(page.props.panel.path.length + 1), url, undefined, 'page');
    const actions = actionsOf(items);
    const endpoint = (action: Action) => `${url}/actions/${encodeURIComponent(action.name)}`;
    const run = (action: Action, trigger: HTMLElement | null) => {
        const denial = states[action.name]?.authorizationNotification;
        if (denial) return void toast({ status: 'danger', title: denial });
        runner.run(action, endpoint(action), trigger);
    };
    const running = actions.find((action) => runner.running === endpoint(action))?.name;
    useActionKeyBindings(actions, states, run, running);
    return (
        <>
            <HeaderActionBar items={items} states={states} running={running} run={run} choice="auto" />
            {runner.modal}
        </>
    );
}
