// @vitest-environment jsdom
import { screen } from '@testing-library/vue';
import type { ScreenSize } from '@halogenhq/core';
import { afterEach, describe, expect, it, onTestFinished, vi } from 'vitest';
import { h, nextTick } from 'vue';
import { useIsBelow } from '@/lib/use-breakpoint';
import { render } from '@/test/render';

afterEach(() => void vi.restoreAllMocks());

function show(breakpoint: ScreenSize) {
    render(() => {
        const isBelow = useIsBelow(breakpoint);
        return () => h('output', isBelow.value ? 'phone' : 'wide');
    });
}

describe('useIsBelow', () => {
    it("reads each of the theme's breakpoints once, however many components ask", () => {
        const read = vi.spyOn(CSSStyleDeclaration.prototype, 'getPropertyValue');
        show('sm');
        show('sm');
        expect(read.mock.calls.filter(([name]) => name === '--breakpoint-sm')).toHaveLength(1);
        expect(screen.getAllByText('wide')).toHaveLength(2);
    });

    it('answers the window as it is from the first render once the page has hydrated', () => {
        show('sm');
        vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
        const drawn: boolean[] = [];
        render(() => {
            const isBelow = useIsBelow('sm');
            return () => void drawn.push(isBelow.value);
        });
        expect(drawn).toEqual([true]);
    });

    it("answers once the theme's stylesheet loads, which WebKit can run the bundle before", async () => {
        const theme = [...document.head.querySelectorAll('style')].find((style) =>
            style.textContent?.includes('--breakpoint-'),
        )!;
        theme.remove();
        onTestFinished(() => document.head.append(theme));
        vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(1000);
        show('xl');
        expect(screen.getByText('wide')).toBeTruthy();

        document.head.append(theme);
        const stylesheet = document.head.appendChild(document.createElement('link'));
        onTestFinished(() => stylesheet.remove());
        stylesheet.dispatchEvent(new Event('load'));
        await nextTick();
        expect(screen.getByText('phone')).toBeTruthy();
    });
});
