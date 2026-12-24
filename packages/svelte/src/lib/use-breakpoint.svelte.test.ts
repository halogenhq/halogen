// @vitest-environment jsdom
import type { ScreenSize } from '@halogenhq/core';
import { afterEach, describe, expect, it, onTestFinished, vi } from 'vitest';
import { useIsBelow } from '@/lib/use-breakpoint.svelte';
import { run } from '@/test/render';

afterEach(() => void vi.restoreAllMocks());

const show = (breakpoint: ScreenSize) => run(() => useIsBelow(() => breakpoint)).result;

describe('useIsBelow', () => {
    it("reads each of the theme's breakpoints once, however many components ask", () => {
        const read = vi.spyOn(CSSStyleDeclaration.prototype, 'getPropertyValue');
        const answers = [show('sm'), show('sm')];
        expect(read.mock.calls.filter(([name]) => name === '--breakpoint-sm')).toHaveLength(1);
        expect(answers.map((below) => below.current)).toEqual([false, false]);
    });

    it('answers the window as it is when a component mounts', () => {
        vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
        expect(show('sm').current).toBe(true);
        // As its first render reads it, before an effect runs.
        expect(run(() => useIsBelow(() => 'sm').current).result).toBe(true);
    });

    it("answers once the theme's stylesheet loads, which WebKit can run the bundle before", () => {
        const theme = [...document.head.querySelectorAll('style')].find((style) =>
            style.textContent?.includes('--breakpoint-'),
        )!;
        theme.remove();
        onTestFinished(() => document.head.append(theme));
        vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(1000);
        const isBelow = show('xl');
        expect(isBelow.current).toBe(false);

        document.head.append(theme);
        const stylesheet = document.head.appendChild(document.createElement('link'));
        onTestFinished(() => stylesheet.remove());
        stylesheet.dispatchEvent(new Event('load'));
        expect(isBelow.current).toBe(true);
    });
});
