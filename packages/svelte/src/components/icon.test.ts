// @vitest-environment jsdom
import { keepIconNodes, type Icon as IconName } from '@halogenhq/core';
import { registerHalogenIcon } from '@halogenhq/core/registry';
import { screen } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import { createRawSnippet, tick } from 'svelte';
import Icon from '@/components/icon.svelte';
import { render } from '@/test/render';

const draw = (name: string, missing?: string) =>
    render(Icon, {
        name: name as IconName,
        class: 'size-4',
        missing: missing ? createRawSnippet(() => ({ render: () => `<b>${missing}</b>` })) : undefined,
    }).container;

// Without the anchors that Svelte leaves in place.
const markupOf = (svg: Element) => svg.innerHTML.replace(/<!--.*?-->/g, '').trim();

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
        expect([...svg.classList]).toEqual(['lucide', 'lucide-newspaper', 'lucide-icon', 'size-4']);
        expect(svg.getAttribute('aria-hidden')).toBe('true');
        expect(svg.getAttribute('viewBox')).toBe('0 0 24 24');
        expect(markupOf(svg)).toBe('<path d="M15 18h-5"></path><circle r="2"></circle>');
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
        expect(markupOf(svg)).toBe('<path d="M4 9h16l-4 6H8z" fill-rule="evenodd" stroke-width="1.5"></path>');
    });

    it('loads a name that no response carried the drawing of', async () => {
        const anchor = draw('anchor', 'None');
        expect(anchor.querySelector('svg')!.childElementCount).toBe(0);
        await vi.waitFor(() => expect(anchor.querySelector('.lucide-anchor circle')).not.toBeNull());

        draw('no-such-icon', 'None');
        expect(await screen.findByText('None')).toBeTruthy();
    });

    it("draws a host's icon from its asset module, and an unregistered one's place empty or as given", async () => {
        registerHalogenIcon('forge-anvil', [['path', { d: 'M4.5 7.5h15v3h-15z', fill: 'currentColor' }]]);
        const anvil = draw('custom:forge-anvil');
        const missing = draw('custom:missing');
        draw('custom:missing', 'Unknown');
        await tick();
        const svg = anvil.querySelector('svg')!;
        expect(svg.getAttribute('aria-hidden')).toBe('true');
        expect(svg.classList.contains('size-4')).toBe(true);
        expect(svg.querySelector('path')?.getAttribute('d')).toBe('M4.5 7.5h15v3h-15z');
        expect(missing.querySelector('svg')!.childElementCount).toBe(0);
        expect(screen.getByText('Unknown')).toBeTruthy();
    });
});
