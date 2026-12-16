// @vitest-environment jsdom
import { keepIconNodes } from '@halogenhq/core';
import { render } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { Icon } from '@/components/icon';

const loaded = vi.hoisted(() => vi.fn());
vi.mock('lucide-react/dynamic', () => {
    loaded();
    return { DynamicIcon: ({ name }: { name: string }) => <svg data-dynamic={name} /> };
});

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
        expect(loaded).not.toHaveBeenCalled();
    });

    it('loads a name that no response carried the drawing of', async () => {
        const { container } = render(<Icon name="anchor" />);
        await vi.waitFor(() => expect(container.querySelector('[data-dynamic="anchor"]')).not.toBeNull());
        expect(loaded).toHaveBeenCalledOnce();
    });
});
