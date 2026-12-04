import { createElement as h } from 'react';

/**
 * The Redirects plugin's notice at the end of the sidebar's navigation: a renamed post keeps its old link. It hides
 * while the sidebar shows only icons.
 *
 * @param {import('@halogenhq/react').RenderHookProps<import('../../../../../resources/js/halogen/redirects-notice.gen').RedirectsNoticeProps>} props
 */
export default function RedirectsNotice({ props }) {
    return h(
        'p',
        {
            className: 'px-4 py-2 text-xs text-muted-foreground group-data-[collapsible=icon]:hidden',
            'data-redirects-notice': '',
        },
        `Renamed posts keep their old ${props.postPath} links.`,
    );
}
