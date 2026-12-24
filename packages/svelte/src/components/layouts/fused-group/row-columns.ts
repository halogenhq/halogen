import type { FusedGroup, ResponsiveCount } from '@halogenhq/core';

// The most columns that the group's `columns` names at any size, or one per field. A fused control never steps down
// with its container; it stacks instead where one row can't hold it.
export function rowColumns(group: FusedGroup): ResponsiveCount {
    const counts = Object.values(group.columns ?? {}).filter((count): count is number => typeof count === 'number');
    return { default: counts.length > 0 ? Math.max(...counts) : group.children.length };
}
