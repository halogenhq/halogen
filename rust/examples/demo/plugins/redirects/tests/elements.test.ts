// @vitest-environment jsdom
import { runPluginElements } from '@halogenhq/conformance/plugin';

/*
 * The plugin's custom elements against the element contract, hosted as every renderer hosts them, with no renderer:
 * the banner under a post's heading, with the old links it kept, and the editors' notice of the redirects that lead
 * nowhere.
 */

runPluginElements({
    load: () => import('../dist/redirects.js'),
    cases: [
        {
            name: 'the banner under the heading of a post that kept no old link',
            kind: 'hook',
            component: 'RedirectsNotice',
            props: { props: { postPath: '/posts/', oldLinks: [] } },
            expect: [{ text: 'Renamed posts keep their old /posts/ links.' }],
        },
        {
            name: 'the banner under the heading of a renamed post, with its old links',
            kind: 'hook',
            component: 'RedirectsNotice',
            props: { props: { postPath: '/posts/', oldLinks: ['/posts/rust-in-2026', '/posts/rust-in-2025'] } },
            expect: [
                {
                    text: "Renamed posts keep their old /posts/ links. This post's old links lead here: /posts/rust-in-2026, /posts/rust-in-2025.",
                },
            ],
        },
        {
            name: "the editors' notice of the redirects that lead nowhere",
            kind: 'hook',
            component: 'BrokenLinksNotice',
            props: { props: { count: 2, url: '/admin/redirects/broken-links' } },
            expect: [{ role: 'link', name: 'Download the list' }],
        },
    ],
});
