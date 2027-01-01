// @vitest-environment jsdom
import { afterEach, describe, expect, it } from 'vitest';
import { holdPlace, markdownEdit } from './markdown-edit';

describe('markdownEdit', () => {
    it('edits the lines a block covers, and toggles a block off', () => {
        expect(markdownEdit('one\ntwo', 1, 5, 'orderedList')).toMatchObject({
            from: 0,
            to: 7,
            insert: '1. one\n2. two',
        });
        expect(markdownEdit('- one\n- two', 0, 11, 'bulletList')).toMatchObject({ insert: 'one\ntwo' });
        expect(markdownEdit('Title', 2, 2, 'heading')).toMatchObject({ insert: '## Title', select: [8, 8] });
        expect(markdownEdit('see', 0, 3, 'link')).toMatchObject({ insert: '[see]()', select: [6, 6] });
        expect(markdownEdit('a', 1, 1, 'codeBlock')).toMatchObject({ from: 0, to: 1, insert: '```\na\n```' });
        expect(markdownEdit('Intro', 5, 5, 'table').insert).toBe('\n\n|  |  |\n| --- | --- |\n|  |  |\n');
    });
});

describe('holdPlace', () => {
    const open = (text: string, cursor: number) => {
        const element = document.createElement('textarea');
        element.value = text;
        element.setSelectionRange(cursor, cursor);
        return element;
    };
    // As a browser does for what the user types, pastes or deletes over `from..to`.
    const write = (element: HTMLTextAreaElement, text: string, from: number, to = from) => {
        element.setRangeText(text, from, to, 'end');
        element.dispatchEvent(new InputEvent('input'));
    };
    // The text with the image in it, and the cursor as `|`.
    const put = (element: HTMLTextAreaElement, { edit }: ReturnType<typeof holdPlace>) => {
        const { from, to, insert, select } = edit('![a](1)');
        element.setRangeText(insert, from, to);
        element.dispatchEvent(new InputEvent('input'));
        element.setSelectionRange(...select);
        return `${element.value.slice(0, select[1])}|${element.value.slice(select[1])}`;
    };
    afterEach(() => void Reflect.deleteProperty(document, 'caretPositionFromPoint'));

    it('goes where the files were let go, and to the cursor where the browser says another element, or none', () => {
        const element = open('One\nTwo', 7);
        const drop = (caret?: object) => {
            if (caret) Object.assign(document, { caretPositionFromPoint: () => caret });
            return holdPlace(element, new MouseEvent('drop') as DragEvent).edit('').from;
        };
        expect(drop()).toBe(7);
        expect(drop({ offsetNode: document.body, offset: 3 })).toBe(7);
        expect(drop({ offsetNode: element, offset: 3 })).toBe(3);
    });

    it('puts each image after the last one, and the cursor after them', () => {
        const element = open('One', 3);
        const place = holdPlace(element);
        put(element, place);
        expect(put(element, place)).toBe('One\n![a](1)\n![a](1)\n|');
    });

    it('keeps the place while the user writes on elsewhere, whose cursor stays', () => {
        const element = open('One\nTwo', 4);
        const place = holdPlace(element);
        write(element, 'Day ', 0);
        write(element, ' three', 11);
        expect(put(element, place)).toBe('Day One\n![a](1)\nTwo three|');
        write(element, '', 0, 4);
        expect(put(element, place)).toBe('|One\n![a](1)\n![a](1)\nTwo three');
        place.release();
    });

    it('goes to the cursor once the user has deleted the text around it', () => {
        const element = open('One two three', 7);
        const place = holdPlace(element);
        write(element, '-', 3, 10);
        expect(put(element, place)).toBe('One-\n![a](1)\n|ree');
    });
});
