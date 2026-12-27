// @vitest-environment jsdom
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { glide } from './glide';

const animate = vi.fn();
const cancel = vi.fn();
let isReduced = false;
let at: Record<string, [number, number]>;
// The names whose glide still runs, with what it has to go.
let running: Record<string, [number, number]>;

document.body.innerHTML = `<div id="root"><div data-slot="grid" id="grid">
    <div id="a"><p></p></div><div id="b"><p></p></div>
</div></div>`;
const root = document.getElementById('root')!;
const item = (id: string) => document.getElementById(id)!;
const glided = () =>
    animate.mock.contexts.map((part, index) => [
        (part as HTMLElement).parentElement!.id,
        animate.mock.calls[index]![0].transform[0],
    ]);

beforeEach(() => {
    animate.mockClear();
    cancel.mockClear();
    isReduced = false;
    running = {};
    at = { grid: [100, 50], a: [100, 50], b: [400, 50] };
    item('a').removeAttribute('data-dragging');
    document.querySelector('[data-drag-preview]')?.remove();
    vi.stubGlobal('matchMedia', () => ({ matches: isReduced }));
    vi.stubGlobal(
        'DOMMatrixReadOnly',
        class {
            e: number;
            f: number;
            constructor(transform: string) {
                [this.e, this.f] = transform.match(/-?\d+/g)!.map(Number) as [number, number];
            }
        },
    );
    vi.stubGlobal('getComputedStyle', (part: Element) => {
        const [x, y] = running[part.parentElement!.id]!;
        return { transform: `translate(${x}px, ${y}px)` };
    });
    Element.prototype.getBoundingClientRect = function () {
        const [x, y] = at[this.id] ?? [0, 0];
        return new DOMRect(x, y, 10, 10);
    };
    Element.prototype.getAnimations = function () {
        return running[this.parentElement?.id ?? ''] ? [{ id: 'halogen-glide', cancel } as unknown as Animation] : [];
    };
    Element.prototype.animate = animate;
});

describe('glide', () => {
    it('moves what each item holds from its last place to the one that a change gives it', () => {
        const play = glide(root);
        at = { ...at, a: [400, 50], b: [100, 90] };
        play();
        expect(glided()).toEqual([
            ['a', 'translate(-300px, 0px)'],
            ['b', 'translate(300px, -40px)'],
        ]);
        expect(animate.mock.calls[0]![0].transform[1]).toBe('none');
    });

    it('leaves alone the items that stay in the grid, wherever the page scrolls it', () => {
        const play = glide(root);
        at = { grid: [100, -50], a: [100, -50], b: [400, 0] };
        play();
        expect(glided()).toEqual([['b', 'translate(0px, -50px)']]);
    });

    it('turns from where a glide has come to, and lets one whose item stays go on', () => {
        running = { a: [-30, 0], b: [20, 0] };
        const play = glide(root);
        at = { ...at, a: [400, 50] };
        play();
        expect(glided()).toEqual([['a', 'translate(-330px, 0px)']]);
        expect(cancel).toHaveBeenCalledOnce();
    });

    it('keeps the dragged item still, and lands it from its copy under the pointer', () => {
        item('a').setAttribute('data-dragging', '');
        document.body.insertAdjacentHTML('beforeend', '<div data-drag-preview id="copy"></div>');
        at = { ...at, copy: [250, 80] };
        const move = glide(root);
        at = { ...at, a: [400, 50], b: [100, 50] };
        move();
        expect(glided()).toEqual([['b', 'translate(300px, 0px)']]);

        animate.mockClear();
        const drop = glide(root);
        item('a').removeAttribute('data-dragging');
        drop();
        expect(glided()).toEqual([['a', 'translate(-150px, 30px)']]);
    });

    it('lets an item that comes appear in its place', () => {
        const play = glide(root);
        const added = document.createElement('div');
        added.append(document.createElement('p'));
        item('grid').append(added);
        play();
        added.remove();
        expect(animate).not.toHaveBeenCalled();
    });

    it('moves nothing under reduced motion, or without a grid', () => {
        isReduced = true;
        const play = glide(root);
        at = { ...at, a: [400, 50] };
        play();
        isReduced = false;
        glide(null)();
        expect(animate).not.toHaveBeenCalled();
    });
});
