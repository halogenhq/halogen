import { colorClass, type Color } from '@halogenhq/core';
import type { ComponentProps, ReactNode } from 'react';
import { Badge } from '@/components/ui/badge';
import { cn } from '@/lib/cn';

// The registry's badge in a schema colour: a record's short state, or a count. It never wraps, and a long state ends in
// an ellipsis within its cell or card.
export function StatusBadge({
    color = 'gray',
    icon,
    className,
    children,
    ...props
}: Omit<ComponentProps<typeof Badge>, 'variant' | 'color'> & { color?: Color; icon?: ReactNode }) {
    return (
        <Badge
            variant={color === 'danger' ? 'destructive' : 'secondary'}
            data-halogen-badge=""
            data-halogen-color={color}
            className={cn(
                'max-w-full',
                color !== 'gray' && color !== 'danger' && colorClass(color, 'subtle'),
                className,
            )}
            {...props}
        >
            {icon}
            <span className="min-w-0 truncate">{children}</span>
        </Badge>
    );
}
