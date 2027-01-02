import { resolveUrl, type Action, type ActionItem, type ActionRecord, type RecordActionState } from '@halogenhq/core';
import { headerSlots, linkedOnNone, pageRecord } from '@halogenhq/core/action-items';
import { actionsOf } from '@halogenhq/core/action-run';
import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { useActionRunner } from '@/components/actions/action-runner';
import { HeaderActionBar, HeaderActions } from '@/components/actions/header-actions';
import { usePageDock } from '@/components/patterns/page-header';
import { useActionLink } from '@/hooks/use-action-link';
import { useHeaderKeyBindings } from '@/hooks/use-key-bindings';
import { toast } from '@/lib/toast';

type Props = {
    actions: ActionItem[];
    states: Record<string, RecordActionState>;
    controls?: ReactNode;
};

export function PageHeaderActions({ record, ...props }: Props & { record?: ActionRecord }) {
    return record ? <HeaderActions {...pageRecord(record)} {...props} choice="auto" /> : <PageActions {...props} />;
}

// A page's actions run on no record, at the page's own URL, whatever draws its content. On a phone they dock as a
// record's do.
function PageActions({ actions: items, states, controls }: Props) {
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
    useHeaderKeyBindings(actions, { states, run, running });
    useActionLink((link) => {
        const action = linkedOnNone(link, actions, states);
        if (action) run(action, null);
        return action !== undefined;
    });
    const { primary } = headerSlots(items, (action) => !!states[action.name], 'auto');
    const dock = usePageDock(!!primary);
    const bar = { items, states, running, run, choice: 'auto' } as const;
    return (
        <>
            {dock ? (
                <>
                    {dock(<HeaderActionBar {...bar} />)}
                    {controls}
                </>
            ) : (
                <HeaderActionBar {...bar} controls={controls} />
            )}
            {runner.modal}
        </>
    );
}
