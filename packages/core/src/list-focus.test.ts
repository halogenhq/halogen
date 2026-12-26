// @vitest-environment jsdom
import { beforeEach, describe, expect, it } from 'vitest';
import { focusList, takeBackFocus } from './list-focus';

const draw = (list: string) => {
    document.body.innerHTML = `<h1 tabindex="-1">Posts</h1><div data-halogen-table>${list}</div>`;
    return document.querySelector<HTMLElement>('[data-halogen-table]')!;
};
const focused = () => document.activeElement!.id || document.activeElement!.tagName;

beforeEach(() => {
    document.body.innerHTML = '';
});

describe('focusList', () => {
    it("lands on a table's caption", () => {
        focusList(draw('<table><caption tabindex="-1"></caption></table><button></button>'));
        expect(focused()).toBe('CAPTION');
    });

    it('lands on the card of the key, or on the first', () => {
        const cards =
            '<li data-record-row="1"><a href="#" id="one"></a></li><li data-record-row="2" tabindex="0" id="two"></li>';
        focusList(draw(cards), '2');
        expect(focused()).toBe('two');
        focusList(draw(cards));
        expect(focused()).toBe('one');
    });

    it("lands on an empty list's button, or on the page's heading without one", () => {
        focusList(draw('<button id="new"></button>'));
        expect(focused()).toBe('new');
        focusList(draw('<p>No posts yet</p>'));
        expect(focused()).toBe('H1');
    });
});

describe('takeBackFocus', () => {
    it('acts only for a control that took the focus away with it', () => {
        const list = draw('<table><caption tabindex="-1"></caption></table><button id="new"></button>');
        const button = document.getElementById('new')!;
        button.focus();
        takeBackFocus(list, button);
        expect(focused()).toBe('new');
        button.remove();
        takeBackFocus(list, button);
        expect(focused()).toBe('CAPTION');
        document.querySelector('h1')!.focus();
        takeBackFocus(list, button);
        expect(focused()).toBe('H1');
    });
});
