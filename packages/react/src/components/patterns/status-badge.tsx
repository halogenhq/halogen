import { colorClass, type Color } from '@halogenhq/core';
import type { ReactNode } from 'react';
import { cn } from '@/lib/cn';

// A span with core's pattern rather than the registry's pill Badge, whose radius the pattern can't win over.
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
        <span
            data-halogen-badge=""
            data-halogen-color={color}
            className={cn('status-badge', colorClass(color, 'subtle'), className)}
        >
            {icon}
            <span data-status-badge-label="">{children}</span>
        </span>
    );
}
