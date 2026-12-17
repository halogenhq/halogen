import { resolveUrl, type Action, type ActionItem, type RecordActionState } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { actionsOf } from '@/components/actions/action-group-menu';
import { useActionRunner } from '@/components/actions/action-runner';
import { HeaderActionBar, linkedOnNone } from '@/components/actions/header-actions';
import { useActionLink } from '@/hooks/use-action-link';
import { useActionKeyBindings } from '@/hooks/use-key-bindings';
import { toast } from '@/lib/toast';

// A page's actions run on no record, at the page's own URL, whatever draws its content.
export function PageHeaderActions({
    actions: items,
    states,
    controls,
}: {
    actions: ActionItem[];
    states: Record<string, RecordActionState>;
    controls?: ReactNode;
}) {
    const page = usePage();
    const url = resolveUrl(page.url).pathname;
    const slug = url.slice(page.props.panel.path.length + 1);
    const runner = useActionRunner({ slug, resourceUrl: url, uploads: { page: slug } });
    const actions = actionsOf(items);
    const endpoint = (action: Action) => `${url}/actions/${encodeURIComponent(action.name)}`;
    const run = (action: Action, trigger: HTMLElement | null) => {
        const denial = states[action.name]?.authorizationNotification;
        if (denial) return void toast({ status: 'danger', title: denial });
        runner.run(action, endpoint(action), trigger);
    };
    const running = actions.find((action) => runner.running === endpoint(action))?.name;
    useActionKeyBindings(actions, { states, run, running });
    useActionLink((link) => {
        const action = linkedOnNone(link, actions, states);
        if (action) run(action, null);
        return action !== undefined;
    });
    return (
        <>
            <HeaderActionBar
                items={items}
                states={states}
                running={running}
                run={run}
                choice="auto"
                controls={controls}
            />
            {runner.modal}
        </>
    );
}
