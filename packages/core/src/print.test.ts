// @vitest-environment jsdom
import { afterEach, expect, it, vi } from 'vitest';
import { isPrinting, watchPrint } from './print';

afterEach(() => vi.unstubAllGlobals());

it('prints a dark page light, with its transitions at their end and its charts free to scale', () => {
    class Transition {
        finish = vi.fn();
    }
    vi.stubGlobal('CSSTransition', Transition);
    const transition = new Transition();
    const spin = { finish: vi.fn() };
    document.getAnimations = () => [transition, spin] as unknown as Animation[];
    document.body.innerHTML = '<div data-slot="chart"><svg id="drawn"></svg><svg viewBox="0 0 4 2"></svg></div>';
    const drawn = document.getElementById('drawn')!;
    vi.spyOn(drawn, 'clientWidth', 'get').mockReturnValue(300);
    vi.spyOn(drawn, 'clientHeight', 'get').mockReturnValue(200);
    const applied: boolean[] = [];
    watchPrint(() => applied.push(isPrinting()));

    window.dispatchEvent(new Event('beforeprint'));
    expect(applied).toEqual([true]);
    expect(transition.finish).toHaveBeenCalledOnce();
    expect(spin.finish).not.toHaveBeenCalled();
    expect(drawn.getAttribute('viewBox')).toBe('0 0 300 200');

    window.dispatchEvent(new Event('afterprint'));
    expect(applied).toEqual([true, false]);
    expect(drawn.hasAttribute('viewBox')).toBe(false);
    expect(document.querySelectorAll('svg[viewBox]')).toHaveLength(1);
});
