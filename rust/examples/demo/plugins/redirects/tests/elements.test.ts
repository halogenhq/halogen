// @vitest-environment jsdom
import { runPluginElements } from '@halogenhq/conformance/plugin';

/*
 * The plugin's custom elements against the element contract, hosted as every renderer hosts them, with no renderer:
 * the banner under a renamed post's heading, and the editors' notice of the redirects that lead nowhere.
 */

runPluginElements({
    load: () => import('../dist/redirects.js'),
    cases: [
        {
            name: 'the banner under the heading of a post',
            kind: 'hook',
            component: 'RedirectsNotice',
            props: { props: { postPath: '/posts/' } },
            expect: [{ text: 'Renamed posts keep their old /posts/ links.' }],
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
