import { LoaderCircleIcon } from 'lucide-react';
import type { ComponentProps } from 'react';
import { cn } from '@/lib/cn';

// What waits says so in its own words, so the drawing is silent. It stands still under reduced motion, as every
// `animate-spin` does by the tokens.
export function Spinner({ className, ...props }: ComponentProps<typeof LoaderCircleIcon>) {
    return <LoaderCircleIcon aria-hidden="true" className={cn('animate-spin', className)} {...props} />;
}
