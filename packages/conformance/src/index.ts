/**
 * The entry of `@halogenhq/conformance`, the suites that say when a renderer is complete, after Refine's
 * `@refinedev/ui-tests`: a renderer's Vitest file passes its `mount` to `runCorpus`, which renders every case of the
 * schema corpus that the package ships, and to `runElements`, which renders a custom element of each kind from
 * `@halogenhq/conformance/elements` in the places the panel hosts them. Both click with Testing Library, query by role,
 * label and text, and fail on a console error or an axe violation. A plugin checks its own custom elements with
 * `runPluginElements` from `@halogenhq/conformance/plugin`, an entry apart from this one and its corpus.
 */

export { runCorpus, type CorpusCase, type CorpusOptions } from './corpus';
export { runElements, type ElementsOptions } from './elements';
export type { Message, Query, RoleQuery } from './harness';
export type {
    ActionScene,
    CustomPageScene,
    DashboardScene,
    FormScene,
    InfolistScene,
    ListScene,
    MenuScene,
    Mount,
    NotificationScene,
    RenderHookScene,
    ResourcePageScene,
    Scene,
    SceneProps,
    Unmount,
    WidgetsScene,
} from './scene';
