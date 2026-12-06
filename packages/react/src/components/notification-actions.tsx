import { isSafeUrl, type Action } from '@halogenhq/core';
import { Link, router } from '@inertiajs/react';
import { Button } from '@ui-sdk/react/button';
import { cn } from 'cn';
import type { MouseEvent } from 'react';
import { isPanelUrl } from '@/components/actions/action-trigger';
import { textColor } from '@/components/columns/color';
import { Icon } from '@/components/icon';
import { buttonVariants } from '@/components/ui/button';

type NotificationActionsProps = {
    actions: Action[];
    /** The panel's path: an action's URL into the panel is an Inertia visit, any other a plain link. */
    panelPath?: string;
    /**
     * Runs when the user picks an action, before its URL opens, such as to close the toast. Preventing the click's
     * default keeps the URL from opening.
     */
    onAction?: (action: Action, event: MouseEvent) => void;
};

/**
 * The actions under a notification's body, links and runs of record actions, which show as links unless they say
 * otherwise. A toast shows them outside
 * Inertia's context, which the panel's `Button` reads its messages from, so they are UI SDK's buttons in its styles.
 * The server refuses a notification whose action opens a URL outside the allowed schemes, and the renderer leaves such
 * an action out too.
 */
export function NotificationActions({ actions, panelPath, onAction }: NotificationActionsProps) {
    const shown = actions.filter((action) => !action.url || isSafeUrl(action.url));
    if (shown.length === 0) return null;
    return (
        <div className="mt-2 flex flex-wrap items-center gap-3">
            {shown.map((action) => (
                <NotificationAction key={action.name} action={action} panelPath={panelPath} onAction={onAction} />
            ))}
        </div>
    );
}

function NotificationAction({
    action,
    panelPath,
    onAction,
}: { action: Action } & Omit<NotificationActionsProps, 'actions'>) {
    const view = action.view ?? 'link';
    const props = {
        className: cn(
            buttonVariants({
                variant: view === 'iconButton' ? 'ghost' : view === 'link' ? 'link' : 'outline',
                size: view === 'iconButton' ? 'icon-sm' : 'sm',
            }),
            view === 'link' && 'h-auto px-0',
            view !== 'button' && action.color && textColor(action.color),
        ),
        'aria-label': view === 'iconButton' ? action.label : undefined,
        title: action.tooltip ?? (view === 'iconButton' ? action.label : undefined),
        onClick: (event: MouseEvent) => onAction?.(action, event),
    };
    const content = (
        <>
            {action.icon && <Icon name={action.icon} />}
            {view !== 'iconButton' && action.label}
        </>
    );
    if (action.runUrl) {
        const runUrl = action.runUrl;
        // The record action's own endpoint authorizes and throttles the run as its button on the record would, and the
        // page shows its toast. The notification stays unless it says to close.
        const run = (event: MouseEvent) => {
            if (action.shouldClose) onAction?.(action, event);
            router.post(runUrl, {}, { preserveScroll: true });
        };
        return (
            <Button {...props} onClick={run}>
                {content}
            </Button>
        );
    }
    if (!action.url) return <Button {...props}>{content}</Button>;
    return (
        <Button {...props} render={link(action.url, action, panelPath)}>
            {content}
        </Button>
    );
}

/** The link to an action's URL: an Inertia link into the panel in the same tab, and a plain link otherwise. */
function link(url: string, action: Action, panelPath: string | undefined) {
    if (action.shouldOpenUrlInNewTab) return <a href={url} target="_blank" rel="noopener noreferrer" />;
    return panelPath && isPanelUrl(url, panelPath) ? <Link href={url} /> : <a href={url} />;
}
