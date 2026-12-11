import type { SharedProps } from './contract.gen';

/**
 * Whether the page's user is a member of the panel: the server sends its navigation only to a user that the panel lets
 * in, so a member's error page renders inside the panel's layout. Any shared prop may be missing on an error page.
 */
export function isMember(props: Partial<SharedProps>): boolean {
    return !!props.auth?.user && (props.panel?.navigation?.length ?? 0) > 0;
}
