/**
 * The entry of `@halogenhq/conformance`, the suites that say when a renderer is complete, after Refine's
 * `@refinedev/ui-tests`: a renderer's Vitest file passes its `mount` to `runCorpus`, which renders every case of the
 * schema corpus that the package ships, clicks with Testing Library, queries by role, label and text, and fails on a
 * console error or an axe violation.
 */

export { runCorpus, type CorpusCase, type CorpusOptions } from './corpus';
export type { Message, Query, RoleQuery } from './harness';
export type { FormScene, InfolistScene, ListScene, Mount, Scene, SceneProps, Unmount } from './scene';
