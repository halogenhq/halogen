// @vitest-environment jsdom
import type { ScreenSize } from '@halogenhq/core';
import { act, cleanup, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, onTestFinished, vi } from 'vitest';
import { useIsBelow } from '@/hooks/use-breakpoint';

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

function Narrow({ breakpoint = 'sm' }: { breakpoint?: ScreenSize }) {
    return <output>{useIsBelow(breakpoint) ? 'phone' : 'wide'}</output>;
}

describe('useIsBelow', () => {
    it("reads each of the theme's breakpoints once, however many components ask and however often they render", () => {
        const read = vi.spyOn(CSSStyleDeclaration.prototype, 'getPropertyValue');
        const { rerender } = render(
            <>
                <Narrow />
                <Narrow />
            </>,
        );
        rerender(
            <>
                <Narrow />
                <Narrow />
                <Narrow />
            </>,
        );
        expect(read.mock.calls.filter(([name]) => name === '--breakpoint-sm')).toHaveLength(1);
        expect(screen.getAllByText('wide')).toHaveLength(3);
    });

    it('answers the window as it is when a component renders', () => {
        vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
        render(<Narrow />);
        expect(screen.getByText('phone')).toBeTruthy();
    });

    it("answers once the theme's stylesheet loads, which WebKit can run the bundle before", () => {
        const theme = [...document.head.querySelectorAll('style')].find((style) =>
            style.textContent?.includes('--breakpoint-'),
        )!;
        theme.remove();
        onTestFinished(() => document.head.append(theme));
        vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(1000);
        render(<Narrow breakpoint="xl" />);
        expect(screen.getByText('wide')).toBeTruthy();

        document.head.append(theme);
        const stylesheet = document.head.appendChild(document.createElement('link'));
        onTestFinished(() => stylesheet.remove());
        act(() => stylesheet.dispatchEvent(new Event('load')));
        expect(screen.getByText('phone')).toBeTruthy();
    });
});
