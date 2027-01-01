// @vitest-environment jsdom
import { runPluginElements } from '@halogenhq/conformance/plugin';

/*
 * The plugin's custom element against the element contract, hosted as every renderer hosts it, with no renderer: the
 * banner under a post's heading, with the old links it kept, in the words that its props bring in the user's language.
 */

const banner = {
    kept: 'Renamed posts keep their old :path links.',
    oldLinksLead: "This post's old links lead here: :links.",
};

runPluginElements({
    load: () => import('../dist/headline-notice.js'),
    cases: [
        {
            name: 'the banner under the heading of a post that kept no old link',
            kind: 'hook',
            component: 'HeadlineNotice',
            props: { props: { postPath: '/posts/', oldLinks: [], ...banner } },
            expect: [{ text: 'Renamed posts keep their old /posts/ links.' }],
        },
        {
            name: 'the banner under the heading of a renamed post, with its old links',
            kind: 'hook',
            component: 'HeadlineNotice',
            props: {
                props: { postPath: '/posts/', oldLinks: ['/posts/rust-in-2026', '/posts/rust-in-2025'], ...banner },
            },
            expect: [
                {
                    text: "Renamed posts keep their old /posts/ links. This post's old links lead here: /posts/rust-in-2026, /posts/rust-in-2025.",
                },
            ],
        },
        {
            name: 'the banner in Vietnamese, as its props word it',
            kind: 'hook',
            component: 'HeadlineNotice',
            props: {
                props: {
                    postPath: '/posts/',
                    oldLinks: ['/posts/rust-in-2026'],
                    kept: 'Bài đổi tên vẫn giữ liên kết :path cũ.',
                    oldLinksLead: 'Liên kết cũ của bài này dẫn về đây: :links.',
                },
            },
            expect: [
                {
                    text: 'Bài đổi tên vẫn giữ liên kết /posts/ cũ. Liên kết cũ của bài này dẫn về đây: /posts/rust-in-2026.',
                },
            ],
        },
    ],
});
