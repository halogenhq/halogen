import type { FormDataConvertible } from '@inertiajs/core';
import type { DatabaseNotification, Flash, NavigationBadge, Panel, PanelUser, Width } from './schema.gen';

/**
 * The props of a built-in field, which a plugin's field also takes: its built-in's props, its value in the form store
 * and the `onChange` that writes it, the id of its control, the ids that describe the control (its helper text and its
 * error), its error, and whether conditions disable it.
 */
export type FieldProps<C> = {
    component: C;
    value: FormDataConvertible;
    onChange: (value: FormDataConvertible) => void;
    onBlur?: () => void;
    id: string;
    ariaDescribedBy?: string;
    error?: string;
    disabled: boolean;
};

export type SharedData = {
    panel: Panel;
    /** The messages of the panel's locale, by key: Halogen's `en` catalog under the host's translations. */
    translations: Record<string, string>;
    auth: { user: PanelUser | null };
    /** The badges of the sidebar's items, by URL, once they load after the page: only a panel with badges has them. */
    navigationBadges?: Record<string, NavigationBadge>;
    /** How many of the user's notifications are unread, which every page of a panel that keeps them carries. */
    unreadDatabaseNotificationsCount?: number;
    /** The user's notifications, newest first, once the drawer asks for them: the pages it has scrolled through. */
    databaseNotifications?: { data: DatabaseNotification[] };
};

export type BreadcrumbItem = { title: string; href?: string };

/**
 * What a page passes to its persistent layout: its title, description and breadcrumbs, the header actions that the
 * renderer draws as its `Node`, and how wide the content is at most, when the resource or the page sets its own width.
 */
export type LayoutProps<Node = unknown> = {
    title: string;
    description?: string;
    breadcrumbs?: BreadcrumbItem[];
    actions?: Node;
    maxContentWidth?: Width | null;
};

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        flashDataType: Flash;
        sharedPageProps: SharedData;
        layoutProps: LayoutProps;
    }
}
