/**
 * The `@halogenhq/react/registry` entry, for the host's asset modules (`Panel::asset_module`): the functions that
 * register the host's components and pages, apart from the renderer, so that an asset module loads only them on the
 * panel's first page.
 */

export { registerHalogenComponent, registerHalogenPage } from '@/lib/registry';
