import type { Scene } from './case.gen';

// The entry `@halogenhq/conformance/scene`, which a binding's page imports without the suites and their test
// framework. The scenes are generated from `conformance/corpus/case.schema.json` (`npm run case:types`): `CorpusScene`
// holds those that the corpus renders, `PreviewScene` those that the element suite and the docs' previews render, and
// `Scene` both.
export type {
    ActionScene,
    CorpusScene,
    CustomPageScene,
    DashboardScene,
    FormScene,
    InfolistScene,
    ListScene,
    MenuScene,
    NotificationScene,
    PreviewScene,
    RenderHookScene,
    ResourcePageScene,
    Scene,
    SceneProps,
    WidgetsScene,
} from './case.gen';
export { isScene, sceneKind, type SceneKind, type ScenesByKind } from './scene-kind';

/** Unmounts what a mount rendered. */
export type Unmount = () => void | Promise<void>;

/**
 * The renderer's binding of the suites: it renders `scene` into `container`, which is in the document, with the
 * renderer's own components, as the panel's pages render them, and resolves once it has rendered, to the function that
 * unmounts it.
 */
export type Mount = (scene: Scene, container: HTMLElement) => Unmount | Promise<Unmount>;
