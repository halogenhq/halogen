// @vitest-environment jsdom
import { keepIconNodes } from '@halogenhq/core';
import { render } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { Icon } from '@/components/icon';

afterEach(() => vi.unstubAllGlobals());

describe('Icon', () => {
    it("draws the server's drawing in the first render, as lucide's own component does", () => {
        keepIconNodes({
            iconNodes: {
                newspaper: [
                    ['path', { d: 'M15 18h-5' }],
                    ['circle', { r: '2' }],
                ],
            },
        });
        const { container } = render(<Icon name="newspaper" className="size-4" />);
        const svg = container.querySelector('svg')!;
        expect([...svg.classList]).toEqual(['lucide', 'lucide-newspaper', 'size-4']);
        expect(svg.getAttribute('aria-hidden')).toBe('true');
        expect(svg.getAttribute('viewBox')).toBe('0 0 24 24');
        expect(svg.innerHTML).toBe('<path d="M15 18h-5"></path><circle r="2"></circle>');
    });

    it("draws an icon set's drawing in the first render, with SVG's attributes", () => {
        keepIconNodes({
            iconNodes: {
                'custom:forge-icons-anvil': [
                    ['path', { d: 'M4 9h16l-4 6H8z', 'fill-rule': 'evenodd', 'stroke-width': '1.5' }],
                ],
            },
        });
        const { container } = render(<Icon name="custom:forge-icons-anvil" className="size-4" />);
        const svg = container.querySelector('svg')!;
        expect(svg.getAttribute('aria-hidden')).toBe('true');
        expect(svg.classList.contains('size-4')).toBe(true);
        expect(svg.innerHTML).toBe('<path d="M4 9h16l-4 6H8z" fill-rule="evenodd" stroke-width="1.5"></path>');
    });

    it('keeps the place of a name without a drawing, and reports it once', () => {
        const report = vi.fn();
        vi.stubGlobal('reportError', report);
        const unknown = 'no-such-icon' as 'anchor';
        for (let i = 0; i < 2; i++) {
            const { container } = render(<Icon name={unknown} />);
            expect(container.querySelector('svg')!.childElementCount).toBe(0);
        }
        expect(report).toHaveBeenCalledOnce();
        expect(String(report.mock.calls[0]![0])).toContain('"no-such-icon"');
    });

    it('draws what it is given for a name without a drawing, and reports nothing', () => {
        const report = vi.fn();
        vi.stubGlobal('reportError', report);
        const { container } = render(<Icon name={'not-an-icon' as 'anchor'} missing={<b>None</b>} />);
        expect(container.innerHTML).toBe('<b>None</b>');
        expect(report).not.toHaveBeenCalled();
    });
});
