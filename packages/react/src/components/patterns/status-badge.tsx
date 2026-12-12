import { colorClass, type Color } from '@halogenhq/core';
import type { ReactNode } from 'react';
import { Badge } from '@/components/ui/badge';
import { cn } from '@/lib/cn';

/** A record's state in a schema colour's subtle tint, with an optional icon before it. */
export function StatusBadge({
    color = 'gray',
    icon,
    className,
    children,
}: {
    color?: Color;
    icon?: ReactNode;
    className?: string;
    children: ReactNode;
}) {
    return (
        <Badge
            data-halogen-badge=""
            data-halogen-color={color}
            className={cn('status-badge', colorClass(color, 'subtle'), className)}
        >
            {icon}
            <span data-status-badge-label="">{children}</span>
        </Badge>
    );
}
