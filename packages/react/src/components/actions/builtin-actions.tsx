import type { Action, BuiltinActionName, IconAlias, MessageKey, Translator } from '@halogenhq/core';
import {
    DownloadIcon,
    EyeIcon,
    LinkIcon,
    PencilIcon,
    PlusIcon,
    RotateCcwIcon,
    Trash2Icon,
    UnlinkIcon,
    UploadIcon,
    type LucideIcon,
} from 'lucide-react';
import { AliasedIcon, Icon } from '@/components/icon';

/** The built-in actions' labels, in the panel's words, on a record, on the selected records and on none. */
const LABELS: Record<BuiltinActionName, MessageKey> = {
    edit: 'actions.edit',
    view: 'actions.view',
    delete: 'actions.delete',
    create: 'resources.actions.new',
    attach: 'actions.attach',
    detach: 'actions.detach',
    associate: 'actions.associate',
    dissociate: 'actions.dissociate',
    export: 'table.export',
    import: 'table.import',
    restore: 'actions.restore',
    'force-delete': 'actions.force_delete',
};
const BULK_LABELS: Partial<Record<BuiltinActionName, MessageKey>> = {
    delete: 'table.selection.delete',
    restore: 'table.selection.restore',
    'force-delete': 'table.selection.force_delete',
};

/**
 * The built-in actions' icons, which are bundled rather than loaded as icon chunks, with the place whose icon
 * `Panel::icons` replaces.
 */
const ICONS: Record<BuiltinActionName, [IconAlias, LucideIcon]> = {
    edit: ['editAction', PencilIcon],
    view: ['viewAction', EyeIcon],
    delete: ['deleteAction', Trash2Icon],
    create: ['createAction', PlusIcon],
    attach: ['attachAction', LinkIcon],
    detach: ['detachAction', UnlinkIcon],
    associate: ['associateAction', LinkIcon],
    dissociate: ['dissociateAction', UnlinkIcon],
    export: ['exportAction', DownloadIcon],
    import: ['importAction', UploadIcon],
    restore: ['restoreAction', RotateCcwIcon],
    'force-delete': ['forceDeleteAction', Trash2Icon],
};

/** The name of a built-in action, such as `delete`, or `undefined` for one of the host's. */
export function builtinName(action: Action): BuiltinActionName | undefined {
    return Object.hasOwn(LABELS, action.name) ? (action.name as BuiltinActionName) : undefined;
}

/** An action's label: the server's, or a built-in action's in the panel's own words, a create's with `modelLabel`. */
export function actionLabel(action: Action, t: Translator, bulk = false, modelLabel?: string) {
    const builtin = builtinName(action);
    if (!builtin) return action.label;
    if (builtin === 'create') return modelLabel === undefined ? action.label : t(LABELS.create, { label: modelLabel });
    return t((bulk && BULK_LABELS[builtin]) || LABELS[builtin]);
}

// A built-in's icon stands for its label or marks a menu's item, as Filament's table and grouped icons do: beside a
// label that the trigger shows, it repeats what the label says.
export function ActionIcon({
    action,
    labelled,
    className,
}: {
    action: Action;
    labelled?: boolean;
    className?: string;
}) {
    const builtin = builtinName(action);
    if (builtin) {
        if (labelled) return null;
        const [alias, fallback] = ICONS[builtin];
        return <AliasedIcon alias={alias} fallback={fallback} className={className} />;
    }
    return action.icon ? <Icon name={action.icon} className={className} /> : null;
}
