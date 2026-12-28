import type { Scene } from './case.gen';

// The entry `@halogenhq/conformance/scene`, which a binding's page imports without the suites and their test
// framework: the scenes, and the page that each stands on. The scenes are generated from
// `conformance/corpus/case.schema.json` (`npm run case:types`): `CorpusScene` holds those that the corpus renders,
// `PreviewScene` those that the element suite and the docs' previews render, and `Scene` both.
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
    PageScene,
    PreviewScene,
    RenderHookScene,
    ResourcePageScene,
    Scene,
    SceneProps,
    WidgetsScene,
} from './case.gen';
export { allowed, listProps, scenePage, type ScenePage } from './scene-page';
export { isScene, sceneKind, type SceneKind, type ScenesByKind } from './scene-kind';

export type Unmount = () => void | Promise<void>;

// Renders `scene` into `container`, which is in the document, with the renderer's own components, and resolves once it
// has rendered, to the function that unmounts it.
export type Mount = (scene: Scene, container: HTMLElement) => Unmount | Promise<Unmount>;
