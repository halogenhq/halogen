// @vitest-environment jsdom
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { useIsBelow } from '@/hooks/use-breakpoint';

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

function Narrow() {
    return <output>{useIsBelow('sm') ? 'phone' : 'wide'}</output>;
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
});
