/**
 * The entry of `@halogenhq/conformance`, the suites that say when a renderer is complete, after Refine's
 * `@refinedev/ui-tests`: a renderer's Vitest file passes its `mount` to `runCorpus`, which renders every case of the
 * schema corpus that the package ships, and to `runElements`, which renders a custom element of each kind from
 * `@halogenhq/conformance/elements` in the places the panel hosts them. Both click with Testing Library, query by role,
 * label and text, and fail on a console error or an axe violation. A plugin checks its own custom elements with
 * `runPluginElements` from `@halogenhq/conformance/plugin`, an entry apart from this one and its corpus. A case and its
 * scene are typed from `conformance/corpus/case.schema.json`, and `sceneKind` tells which scene a binding renders,
 * which `@halogenhq/conformance/scene` exports with the scenes' types alone, for a binding's page outside the suites.
 */

export { runCorpus, type CorpusOptions } from './corpus';
export { runElements, type ElementsOptions } from './elements';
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
