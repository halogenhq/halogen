import { describe, expect, it } from 'vitest';
import { richTextLines } from './rich-text-lines';

const p = (text: string) => ({ tag: 'p', text });

describe('richTextLines', () => {
    it("reads a text's blocks out of its HTML, and leaves its markup", () => {
        const html =
            '<h2 id="a">A <em>title</em></h2><p>Some <strong>bold</strong> words<br>and more</p><p></p>' +
            '<ul><li><p>One</p></li><li>Two</li></ul><img src=x onerror=alert(1)>' +
            '<figure><img src="/a.png" alt="Chairs"><figcaption>The <em>room</em></figcaption></figure>' +
            '<table><tbody><tr><th><p>Name</p></th><td><p>Age</p></td></tr></tbody></table><blockquote><p>Said</p></blockquote>';
        expect(richTextLines(html)).toEqual([
            { tag: 'h2', text: 'A title' },
            p('Some bold wordsand more'),
            p('One'),
            p('Two'),
            p('The room'),
            p(' Name Age'),
            p('Said'),
        ]);
    });

    it("reads the same of an editor's document", () => {
        const text = (words: string) => ({ type: 'text', text: words });
        const paragraph = (...content: object[]) => ({ type: 'paragraph', content });
        const document = {
            type: 'doc',
            content: [
                { type: 'heading', attrs: { level: 3 }, content: [text('A '), { ...text('title'), marks: [] }] },
                paragraph(text('Some words'), { type: 'hardBreak' }),
                { type: 'paragraph' },
                { type: 'bulletList', content: [{ type: 'listItem', content: [paragraph(text('One'))] }] },
            ],
        };
        expect(richTextLines(document)).toEqual([{ tag: 'h3', text: 'A title' }, p('Some words'), p('One')]);
    });

    it('finds none in an empty value', () => {
        for (const value of [null, undefined, '', '<p></p>', {}]) expect(richTextLines(value)).toEqual([]);
    });
});
