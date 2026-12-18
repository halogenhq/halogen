// @vitest-environment jsdom
import { runPluginElements } from '@halogenhq/conformance/plugin';

/*
 * The plugin's custom elements against the element contract, hosted as every renderer hosts them, with no renderer:
 * the banner under a post's heading, with the old links it kept, and the editors' notice of the redirects that lead
 * nowhere, each in the words that its props bring in the user's language.
 */

const banner = {
    kept: 'Renamed posts keep their old :path links.',
    oldLinksLead: "This post's old links lead here: :links.",
};

runPluginElements({
    load: () => import('../dist/redirects.js'),
    cases: [
        {
            name: 'the banner under the heading of a post that kept no old link',
            kind: 'hook',
            component: 'RedirectsNotice',
            props: { props: { postPath: '/posts/', oldLinks: [], ...banner } },
            expect: [{ text: 'Renamed posts keep their old /posts/ links.' }],
        },
        {
            name: 'the banner under the heading of a renamed post, with its old links',
            kind: 'hook',
            component: 'RedirectsNotice',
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
            name: "the editors' notice of the redirects that lead nowhere",
            kind: 'hook',
            component: 'BrokenLinksNotice',
            props: {
                props: {
                    count: 2,
                    url: '/admin/redirects/broken-links',
                    lead: '2 redirects lead nowhere.',
                    download: 'Download the list',
                },
            },
            expect: [{ role: 'link', name: 'Download the list' }],
        },
        {
            name: 'the banner in Vietnamese, as its props word it',
            kind: 'hook',
            component: 'RedirectsNotice',
            props: {
                props: {
                    postPath: '/posts/',
                    oldLinks: ['/posts/rust-in-2026'],
                    kept: 'Bài viết đổi tên vẫn giữ các liên kết :path cũ.',
                    oldLinksLead: 'Các liên kết cũ của bài viết này dẫn về đây: :links.',
                },
            },
            expect: [
                {
                    text: 'Bài viết đổi tên vẫn giữ các liên kết /posts/ cũ. Các liên kết cũ của bài viết này dẫn về đây: /posts/rust-in-2026.',
                },
            ],
        },
        {
            name: "the editors' notice in Vietnamese",
            kind: 'hook',
            component: 'BrokenLinksNotice',
            props: {
                props: {
                    count: 2,
                    url: '/admin/redirects/broken-links',
                    lead: '2 chuyển hướng không dẫn đến đâu.',
                    download: 'Tải danh sách về',
                },
            },
            expect: [{ role: 'link', name: 'Tải danh sách về' }],
        },
    ],
});
