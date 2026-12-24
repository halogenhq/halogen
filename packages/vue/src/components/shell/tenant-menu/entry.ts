import { buttonVariants } from '@/components/patterns/button';
import { cn } from '@/lib/cn';

export const ENTRY = cn(buttonVariants({ variant: 'ghost', size: 'sm' }), 'w-full justify-start gap-2 font-normal');
