// @vitest-environment jsdom
import type { AssetModule } from '@halogenhq/core';
import { act, cleanup, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';

type RatingProps = { props: { text: string } };

// A plugin's rating, as a component of this renderer and as a custom element for every other one. The panel sends
// the module of its renderer alone, or the element's where the plugin has none of the renderer's (T65.18).
const component: AssetModule = { url: '/vendor/acme/rating.js', components: ['AcmeRating'] };
const element: AssetModule = { url: '/vendor/acme/rating-elements.js', components: ['AcmeRating'] };

class Rating extends HTMLElement {
    set props(props: RatingProps['props']) {
        this.textContent = props.text;
    }
}

afterEach(cleanup);

// A page load: a registry of its own, which the modules that the page names fill as they load.
async function load(modules: AssetModule[]) {
    vi.resetModules();
    vi.doMock(component.url, async () => {
        const { registerHalogenComponent } = await import('@halogenhq/core/registry');
        const RatingComponent = ({ props }: RatingProps) => <p>{props.text}</p>;
        registerHalogenComponent('AcmeRating', () => Promise.resolve({ default: RatingComponent }));
        return {};
    });
    vi.doMock(element.url, async () => {
        const { registerHalogenElement } = await import('@halogenhq/core/registry');
        registerHalogenElement('AcmeRating', 'acme-rating', async () => {
            if (!customElements.get('acme-rating')) customElements.define('acme-rating', Rating);
        });
        return {};
    });
    const registry = await import('@halogenhq/core/registry');
    const { HostComponent } = await import('@/components/host-component');
    await registry.loadAssetModules(modules);
    await act(async () => {
        render(<HostComponent name="AcmeRating" props={{ props: { text: 'Four of five' } }} />);
    });
    return registry;
}

describe("a plugin's component that ships for this renderer and as a custom element", () => {
    it('draws the component of its module for the renderer, and leaves its element unloaded', async () => {
        const error = vi.spyOn(window, 'reportError');
        const registry = await load([component]);

        expect(screen.getByText('Four of five').tagName).toBe('P');
        expect(registry.registeredElement('AcmeRating')).toBeUndefined();
        expect(error).not.toHaveBeenCalled();
        error.mockRestore();
    });

    it('draws its custom element where the plugin has no module for the renderer', async () => {
        await load([element]);

        expect(screen.getByText('Four of five').tagName).toBe('ACME-RATING');
    });

    it('fails to register the second of both kinds, which is why the panel never sends both', async () => {
        const error = vi.spyOn(window, 'reportError').mockImplementation(() => {});
        await load([component, element]);

        // The test's module loader wraps what the module threw.
        expect(error).toHaveBeenCalledWith(
            expect.objectContaining({
                message: `halogen: an asset module failed to load: ${element.url}`,
                cause: expect.objectContaining({
                    cause: new Error(
                        'Another module already registered AcmeRating. Remove the duplicate registration or rename it.',
                    ),
                }),
            }),
        );
        error.mockRestore();
    });
});
