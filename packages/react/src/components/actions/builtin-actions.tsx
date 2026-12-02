import { EyeIcon, LinkIcon, PencilIcon, PlusIcon, Trash2Icon, UnlinkIcon, type LucideIcon } from 'lucide-react';
import { Icon } from '@/components/icon';
import type { MessageKey, Translator } from '@/lib/i18n';
import type { Action, BuiltinActionName } from '@/types';

/** The built-in actions' labels, in the panel's words, on a record and on the selected records. */
const LABELS: Record<BuiltinActionName, MessageKey> = {
    edit: 'actions.edit',
    view: 'actions.view',
    delete: 'actions.delete',
    create: 'actions.create',
    attach: 'actions.attach',
    detach: 'actions.detach',
    associate: 'actions.associate',
    dissociate: 'actions.dissociate',
};
const BULK_LABELS: Partial<Record<BuiltinActionName, MessageKey>> = { delete: 'table.selection.delete' };

/** The built-in actions' icons, which the renderer always shows, so they aren't loaded as icon chunks. */
const ICONS: Record<BuiltinActionName, LucideIcon> = {
    edit: PencilIcon,
    view: EyeIcon,
    delete: Trash2Icon,
    create: PlusIcon,
    attach: LinkIcon,
    detach: UnlinkIcon,
    associate: LinkIcon,
    dissociate: UnlinkIcon,
};

/** The name of a built-in action, such as `delete`, or `undefined` for one of the host's. */
export function builtinName(action: Action): BuiltinActionName | undefined {
    return Object.hasOwn(LABELS, action.name) ? (action.name as BuiltinActionName) : undefined;
}

/** An action's label: the server's, or a built-in action's in the panel's own words. */
export function actionLabel(action: Action, t: Translator, bulk = false) {
    const builtin = builtinName(action);
    if (!builtin) return action.label;
    return t((bulk && BULK_LABELS[builtin]) || LABELS[builtin]);
}

/** An action's icon, if it has one. */
export function ActionIcon({ action, className }: { action: Action; className?: string }) {
    const builtin = builtinName(action);
    if (builtin) {
        const BuiltinIcon = ICONS[builtin];
        return <BuiltinIcon className={className} />;
    }
    return action.icon ? <Icon name={action.icon} className={className} /> : null;
}
