// `@halogenhq/conformance`: a renderer's Vitest files pass its `mount` to each `run…` suite. A plugin checks its own custom
// elements with `runPluginElements` from `@halogenhq/conformance/plugin`, an entry apart from the corpus.

export { runAccounts, type AccountsOptions } from './accounts';
export { runActions, type ActionsOptions } from './actions';
export { runAssistant, type AssistantOptions } from './assistant';
export { runActivity, type ActivityOptions } from './activity';
export { runColumns, type ColumnsOptions } from './columns';
export { runCorpus, type CorpusOptions } from './corpus';
export { runDates, type DatesOptions } from './dates';
export { runDiscussions, type DiscussionsOptions } from './discussions';
export { runEditors, type EditorsOptions } from './editors';
export { runElements, type ElementsOptions } from './elements';
export { runEntries, type EntriesOptions } from './entries';
export { runFields, type FieldsOptions } from './fields';
export { runFilters, type FiltersOptions } from './filters';
export { runForms, type FormsOptions } from './forms';
export { runItems, type ItemsOptions } from './items';
export { runLayouts, type LayoutsOptions } from './layouts';
export { runList, type ListOptions } from './list';
export { runManagers, type ManagersOptions } from './managers';
export { runNetwork, type NetworkOptions } from './network';
export { runPages, type PagesOptions } from './pages';
export { runPalette, type PaletteOptions } from './palette';
export { runSelects, type SelectsOptions } from './selects';
export { runShell, type ShellOptions } from './shell';
export { runTable, type TableOptions } from './table';
export { runUploads, type UploadsOptions } from './uploads';
export { runWidgets, type WidgetsOptions } from './widgets';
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
    type PageScene,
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
