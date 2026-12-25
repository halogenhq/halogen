// @vitest-environment jsdom
import { keepIconNodes, type Icon as IconName } from '@halogenhq/core';
import { registerHalogenIcon } from '@halogenhq/core/registry';
import { screen } from '@testing-library/vue';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { h, nextTick } from 'vue';
import Icon from '@/components/icon.vue';
import { render } from '@/test/render';

const draw = (name: string, missing?: string) =>
    render(
        () => () =>
            h(Icon, { name: name as IconName, class: 'size-4' }, missing ? { missing: () => h('b', missing) } : {}),
    ).container;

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
        const svg = draw('newspaper').querySelector('svg')!;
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
        const svg = draw('custom:forge-icons-anvil').querySelector('svg')!;
        expect(svg.getAttribute('aria-hidden')).toBe('true');
        expect(svg.classList.contains('size-4')).toBe(true);
        expect(svg.innerHTML).toBe('<path d="M4 9h16l-4 6H8z" fill-rule="evenodd" stroke-width="1.5"></path>');
    });

    it('keeps the place of a name without a drawing, and reports it once', async () => {
        const report = vi.fn();
        vi.stubGlobal('reportError', report);
        for (let i = 0; i < 2; i++) {
            expect(draw('no-such-icon').querySelector('svg')!.childElementCount).toBe(0);
            await nextTick();
        }
        expect(report).toHaveBeenCalledOnce();
        expect(String(report.mock.calls[0]![0])).toContain('"no-such-icon"');
    });

    it('draws what it is given for a name without a drawing, and reports nothing', async () => {
        const report = vi.fn();
        vi.stubGlobal('reportError', report);
        draw('not-an-icon', 'None');
        await nextTick();
        expect(screen.getByText('None')).toBeTruthy();
        expect(report).not.toHaveBeenCalled();
    });

    it("draws a host's icon from its asset module, and an unregistered one's place empty or as given", async () => {
        registerHalogenIcon('forge-anvil', [['path', { d: 'M4.5 7.5h15v3h-15z', fill: 'currentColor' }]]);
        vi.stubGlobal('reportError', vi.fn());
        const anvil = draw('custom:forge-anvil');
        const missing = draw('custom:missing');
        draw('custom:missing', 'Unknown');
        await nextTick();
        const svg = anvil.querySelector('svg')!;
        expect(svg.getAttribute('aria-hidden')).toBe('true');
        expect(svg.classList.contains('size-4')).toBe(true);
        expect(svg.querySelector('path')?.getAttribute('d')).toBe('M4.5 7.5h15v3h-15z');
        expect(missing.querySelector('svg')!.childElementCount).toBe(0);
        expect(screen.getByText('Unknown')).toBeTruthy();
    });
});
