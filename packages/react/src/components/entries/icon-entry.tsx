import type { IconEntry } from '@halogenhq/core';
import { IconValue } from '@/components/columns/icon-column';

/**
 * The value as an icon column shows it (see `IconColumnCell`): with `boolean`, a check or a cross in success or danger,
 * and otherwise the icon that `icons[value]` names. Without one it shows its `placeholder`.
 */
export function IconEntryContent({ component, value }: { component: IconEntry; value: unknown }) {
    return (
        <div className="flex text-sm">
            <IconValue format={component} value={value} placeholder={component.placeholder} />
        </div>
    );
}
