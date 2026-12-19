// `@halogenhq/conformance`: a renderer's Vitest file passes its `mount` to `runCorpus`, `runElements`, `runList` and
// `runActions`. A plugin checks its own custom elements with `runPluginElements` from `@halogenhq/conformance/plugin`,
// an entry apart from the corpus.

export { runActions, type ActionsOptions } from './actions';
export { runCorpus, type CorpusOptions } from './corpus';
export { runElements, type ElementsOptions } from './elements';
export { runList, type ListOptions } from './list';
export type { CorpusCase, Message, Query, RoleQuery } from './case.gen';
export {
    isScene,
    sceneKind,
    type ActionScene,
    type CorpusScene,
    type CustomPageScene,
    type DashboardScene,
    type FormScene,
    type InfolistScene,
    type ListScene,
    type MenuScene,
    type Mount,
    type NotificationScene,
    type PreviewScene,
    type RenderHookScene,
    type ResourcePageScene,
    type Scene,
    type SceneKind,
    type SceneProps,
    type ScenesByKind,
    type Unmount,
    type WidgetsScene,
} from './scene';
