import { Link } from '@inertiajs/react';
import type { ComponentProps } from 'react';
import { cn } from '@/lib/cn';

/** The look of an auth page's secondary link, in a sentence or on a line of its own under the form. */
export const AUTH_LINK =
    'rounded-sm text-primary-text underline underline-offset-4 outline-ring hover:no-underline focus-visible:outline-2 focus-visible:outline-offset-2';

/** An auth page's secondary way on, on a line of its own under the form, such as Back to login. */
export function AuthLink({ className, ...props }: ComponentProps<typeof Link>) {
    return <Link className={cn('self-center text-sm', AUTH_LINK, className)} {...props} />;
}

/** An auth page's secondary action, such as Log out or Use a recovery code, drawn as its secondary links are. */
export function AuthLinkButton({ className, ...props }: ComponentProps<'button'>) {
    return <button type="button" className={cn('self-center text-sm', AUTH_LINK, className)} {...props} />;
}
