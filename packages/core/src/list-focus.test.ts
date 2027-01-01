// @vitest-environment jsdom
import { beforeEach, describe, expect, it } from 'vitest';
import { focusCellBeside, focusList, focusNeighbour, takeBackFocus, passChipFocus } from './list-focus';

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

describe('focusCellBeside', () => {
    const input = (id: string, more = '') => `<input id="${id}" value="${id}" ${more} />`;
    const row = (key: string, stock: string, price: string) =>
        `<tr data-record-row="${key}"><td data-column="stock">${stock}</td><td data-column="price">${price}</td></tr>`;
    const beside = (id: string, step: 1 | -1) => [focusCellBeside(document.getElementById(id)!, step), focused()];

    it('goes along the inputs of one column, past a row that has none to type in, and stops at the ends', () => {
        draw(`<table><thead><tr><th data-column="stock">${input('search')}</th></tr></thead><tbody>
            ${row('1', input('stock-1'), input('price-1'))}
            ${row('2', input('stock-2', 'disabled'), input('price-2'))}
            ${row('3', '12', input('price-3'))}
            ${row('4', input('stock-4'), input('price-4'))}
        </tbody></table>`);
        expect(beside('stock-1', 1)).toEqual([true, 'stock-4']);
        const reached = document.activeElement as HTMLInputElement;
        expect([reached.selectionStart, reached.selectionEnd], 'its text is selected').toEqual([0, 7]);
        expect(beside('stock-4', 1)).toEqual([false, 'stock-4']);
        expect(beside('stock-4', -1)).toEqual([true, 'stock-1']);
        expect(beside('stock-1', -1)).toEqual([false, 'stock-1']);
    });

    it('stays in its own list beside one that a row opens', () => {
        draw(`<table><tbody>${row('1', input('stock-1'), '')}</tbody></table>
            <div data-halogen-table><table><tbody>${row('7', input('stock-7'), '')}</tbody></table></div>`);
        expect(focusCellBeside(document.getElementById('stock-1')!, 1)).toBe(false);
    });
});

it('passes the focus of an item that leaves to the next one, or to the one before it', () => {
    document.body.innerHTML = ['a', 'b', 'c'].map((id) => `<li><button id="${id}" data-remove></button></li>`).join('');
    const pass = (id: string) => focusNeighbour(document.getElementById(id)!, '[data-remove]');
    expect([pass('a'), focused()]).toEqual([true, 'b']);
    expect([pass('c'), focused()]).toEqual([true, 'b']);
    document.body.innerHTML = '<li><button id="a" data-remove></button></li>';
    expect(pass('a')).toBe(false);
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

it("passes the focus of a filter's chip that goes to the next one, and the last one's to the list", () => {
    const chip = (id: string) => `<li><button id="${id}" data-filter-chip-remove></button></li>`;
    draw(`<table><caption tabindex="-1"></caption></table>${chip('a')}${chip('b')}`);
    passChipFocus(document.getElementById('a')!);
    expect(focused()).toBe('b');
    document.getElementById('a')!.closest('li')!.remove();
    passChipFocus(document.getElementById('b')!);
    expect(focused()).toBe('CAPTION');
});
