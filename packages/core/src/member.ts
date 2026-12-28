import type { SharedProps } from './contract.gen';

// The server sends the navigation, and the resources whose records the user creates, only to a user that the panel lets
// in, though either may be empty, and a null tenant is that of a user outside one. A member's error page renders inside
// the panel's layout. Any shared prop may be missing on an error page.
/** @internal */
export function isMember({ auth, panel }: Partial<SharedProps>): boolean {
    return !!auth?.user && panel?.tenant !== null && !!(panel?.navigation ?? panel?.creatableResources);
}
