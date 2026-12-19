// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from 'vitest';
import { finalFocus, originOf, restoreFocus } from './action-focus';

// A list of three records, each a row with its link and its action's trigger.
function list() {
    document.body.innerHTML = `
        <section data-halogen-table>
            <table>
                <caption tabindex="-1">Posts</caption>
                <tbody>
                    ${['1', '2', '3']
                        .map(
                            (key) => `<tr data-record-row="${key}">
                                <td><a href="/admin/posts/${key}">Post ${key}</a></td>
                                <td><button>Delete ${key}</button></td>
                            </tr>`,
                        )
                        .join('')}
                </tbody>
            </table>
        </section>`;
    return (name: string) => [...document.querySelectorAll('button')].find((button) => button.textContent === name)!;
}

const row = (key: string) => document.querySelector<HTMLElement>(`[data-record-row="${key}"]`)!;
const link = (key: string) => row(key).querySelector('a')!;

afterEach(() => {
    document.body.innerHTML = '';
    vi.unstubAllGlobals();
});

describe('the focus after an action’s modal', () => {
    it('goes back to the trigger while it stays', () => {
        const trigger = list()('Delete 2');
        expect(finalFocus(originOf(trigger))).toBe(trigger);
    });

    it("goes to its row's link once the trigger is gone, or to the row that took the row's place", () => {
        const origin = originOf(list()('Delete 2'));
        origin.trigger!.remove();
        expect(finalFocus(origin)).toBe(link('2'));
        row('2').remove();
        expect(finalFocus(origin)).toBe(link('3'));
        row('3').remove();
        expect(finalFocus(origin), 'or else the last').toBe(link('1'));
        row('1').remove();
        expect(finalFocus(origin), "or else the list's caption").toBe(document.querySelector('caption'));
    });

    it('goes to the row itself where the keyboard moves along the rows', () => {
        const origin = originOf(list()('Delete 2'));
        row('2').tabIndex = 0;
        origin.trigger!.remove();
        expect(finalFocus(origin)).toBe(row('2'));
    });

    it("goes to the page's list when nothing opened the modal, as a link does", () => {
        list();
        expect(finalFocus(originOf(null))).toBe(document.querySelector('caption'));
    });

    it('takes back the focus that the page dropped as the run took the row away, and leaves the user’s own', () => {
        vi.stubGlobal('requestAnimationFrame', (frame: () => void) => frame());
        const origin = originOf(list()('Delete 2'));
        row('2').remove();
        restoreFocus(origin);
        expect(document.activeElement).toBe(link('3'));

        link('1').focus();
        restoreFocus(origin);
        expect(document.activeElement, 'a focus that the user moved stays').toBe(link('1'));
    });
});
