import { describe, expect, it } from 'vitest';
import { markdownEdit } from './markdown-edit';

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
