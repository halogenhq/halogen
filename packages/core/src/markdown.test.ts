// @vitest-environment jsdom
import { describe, expect, it } from 'vitest';
import { answerText, renderAnswer, renderMarkdown } from './markdown';

describe('renderMarkdown', () => {
    it("draws a field's Markdown as GitHub does, or its HTML, and drops what runs script", () => {
        expect(renderMarkdown('**Hello** ~~world~~')).toBe('<p><strong>Hello</strong> <del>world</del></p>\n');
        expect(renderMarkdown('<a href="javascript:alert(1)">x</a>')).toBe('<p><a>x</a></p>\n');
        expect(renderMarkdown('<p onclick="alert(1)">Hi</p>', { markdown: false })).toBe('<p>Hi</p>');
        expect(renderMarkdown('![Cover](/storage/cover.png)')).toContain('<img src="/storage/cover.png" alt="Cover">');
    });
});

describe('renderAnswer', () => {
    const answer = (markdown: string) => renderAnswer(markdown, '/admin');

    it('draws the Markdown that an answer is written in, with links within the panel', () => {
        expect(answer('**12 posts** wait:\n\n- [Rust in production](/admin/posts/7)')).toBe(
            '<p><strong>12 posts</strong> wait:</p>\n<ul>\n<li><a href="/admin/posts/7">Rust in production</a></li>\n</ul>\n',
        );
        expect(answer('| Stage | Posts |\n| --- | ---: |\n| Draft | 3 |')).toContain('<td align="right">3</td>');
        expect(answer(`[Edit it](${window.location.origin}/admin/posts/7/edit)`)).toContain('<a href=');
    });

    it.each([
        ['an image', '![the cover](https://evil.example/collect?data=fees)', 'the cover'],
        ['an image by reference', '![the cover][1]\n\n[1]: https://evil.example/a.png', 'the cover'],
        ['a link out', '[see](https://evil.example/collect?data=fees)', 'see'],
        ['a link by reference', '[see][1]\n\n[1]: https://evil.example', 'see'],
        ['an autolink', '<https://evil.example>', 'https://evil.example'],
        ['a bare address', 'Go to https://evil.example now', 'https://evil.example'],
        ['a data URL', '[see](data:text/html,<script>alert(1)</script>)', 'see'],
        ['a script URL', '[see](javascript:alert(1))', 'see'],
        ['a link to another panel', '[see](/other/posts/7)', 'see'],
        ["a link whose address doesn't parse", '[see](http://exa%00mple.com/)', 'see'],
    ])('shows %s as its text, which makes no request', (_, markdown, text) => {
        const html = answer(markdown);
        expect(html).toContain(text);
        expect(html).not.toMatch(/<img|<a |src=|href=/);
    });

    it('keeps the words that a narrow no-break space joins together, at the width of a space', () => {
        expect(answer('Cleared on 5\u202fOct\u202f2026 at 9:41\u202fAM')).toBe(
            '<p>Cleared on 5&nbsp;Oct&nbsp;2026 at 9:41&nbsp;AM</p>\n',
        );
    });

    it('shows HTML as it was written', () => {
        const html = answer('<img src="https://evil.example/a.png" onerror="alert(1)"> <b>bold</b>');
        expect(html).not.toMatch(/<img|<b>/);
        expect(html).toContain('&lt;b&gt;bold&lt;/b&gt;');
    });
});

describe('answerText', () => {
    it('reads an answer as its words, each block apart, without the marks or what leaves the panel', () => {
        const markdown = [
            '## Review desk',
            '**12 posts** wait:',
            '- [Rust in production](/admin/posts/7)\n- ![cover](https://evil.example/a.png)',
            '| Stage | Posts |\n| --- | ---: |\n| Draft | 3 |',
        ].join('\n\n');
        expect(answerText(markdown, '/admin')).toBe(
            'Review desk 12 posts wait: Rust in production cover Stage Posts Draft 3',
        );
    });
});
