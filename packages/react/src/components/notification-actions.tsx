import { Link } from '@inertiajs/react';
import { cn } from 'cn';
import type { MouseEvent } from 'react';
import { isPanelUrl } from '@/components/actions/action-trigger';
import { textColor } from '@/components/columns/color';
import { Icon } from '@/components/icon';
import { Button } from '@/components/ui/button';
import type { Action } from '@/types';

/** The schemes that a notification's action may open, as the server allows them: any other could run script. */
const SCHEMES = ['http:', 'https:', 'mailto:', 'tel:'];

/** Whether `url`, relative or absolute, opens with one of the allowed schemes, as the browser parses it. */
export function isAllowedUrl(url: string) {
    try {
        return SCHEMES.includes(new URL(url, window.location.href).protocol);
    } catch {
        return false;
    }
}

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
 * The links under a notification's body, which show as links unless they say otherwise. The server refuses a
 * notification whose action opens a URL outside the allowed schemes, and the renderer leaves such an action out too.
 */
export function NotificationActions({ actions, panelPath, onAction }: NotificationActionsProps) {
    const shown = actions.filter((action) => !action.url || isAllowedUrl(action.url));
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
        variant: view === 'iconButton' ? 'ghost' : view === 'link' ? 'link' : 'outline',
        size: view === 'iconButton' ? 'icon-sm' : 'sm',
        className: cn(view === 'link' && 'h-auto px-0', view !== 'button' && action.color && textColor(action.color)),
        'aria-label': view === 'iconButton' ? action.label : undefined,
        title: action.tooltip ?? (view === 'iconButton' ? action.label : undefined),
        onClick: (event: MouseEvent) => onAction?.(action, event),
    } as const;
    const content = (
        <>
            {action.icon && <Icon name={action.icon} />}
            {view !== 'iconButton' && action.label}
        </>
    );
    if (!action.url) return <Button {...props}>{content}</Button>;
    return (
        <Button {...props} nativeButton={false} render={link(action.url, action, panelPath)}>
            {content}
        </Button>
    );
}

/** The link to an action's URL: an Inertia link into the panel in the same tab, and a plain link otherwise. */
function link(url: string, action: Action, panelPath: string | undefined) {
    if (action.shouldOpenUrlInNewTab) return <a href={url} target="_blank" rel="noopener noreferrer" />;
    return panelPath && isPanelUrl(url, panelPath) ? <Link href={url} /> : <a href={url} />;
}
