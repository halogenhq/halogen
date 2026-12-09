// @vitest-environment jsdom
import type { Scene } from '@halogenhq/conformance';
import { usePage } from '@inertiajs/react';
import { act, render, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';
import translations from '../../../crates/halogen/resources/lang/en.json';
import { scenePage, SceneView } from '../preview/scene';

// The scenes of the docs' live previews, which `examples/shop/tests/docs_previews.rs` writes from the pages' samples.
const scenes = import.meta.glob<Scene>('../../../examples/shop/previews/**/*.json', { eager: true, import: 'default' });

it('has the scenes of the docs pages that show a preview', () => {
    expect(Object.keys(scenes).length).toBeGreaterThan(0);
});

it.each(Object.entries(scenes))('draws %s with no unknown component and no error', async (_, scene) => {
    const errors = vi.spyOn(console, 'error');
    vi.mocked(usePage).mockReturnValue(scenePage(scene) as ReturnType<typeof usePage>);
    const { unmount } = await act(async () => render(<SceneView scene={scene} />));
    // A component that loads its chunk, such as the wizard, draws once the chunk is in.
    await waitFor(() => expect(document.body.textContent).not.toBe(''));
    expect(document.body.textContent).not.toContain(translations['forms.unknown_component']);
    expect(errors).not.toHaveBeenCalled();
    act(unmount);
    errors.mockRestore();
});
