import type {
    ActionScene,
    CustomPageScene,
    DashboardScene,
    FormScene,
    InfolistScene,
    ListScene,
    MenuScene,
    NotificationScene,
    PageScene,
    RenderHookScene,
    ResourcePageScene,
    Scene,
    WidgetsScene,
} from './case.gen';

export type ScenesByKind = {
    form: FormScene;
    infolist: InfolistScene;
    list: ListScene;
    widgets: WidgetsScene;
    dashboard: DashboardScene;
    renderHook: RenderHookScene;
    customPage: CustomPageScene;
    action: ActionScene;
    resourcePage: ResourcePageScene;
    page: PageScene;
    notification: NotificationScene;
    menu: MenuScene;
};

// A scene's keys tell its kind, since the frozen corpus gives it no `kind`.
export type SceneKind = keyof ScenesByKind;

// The order tells apart the kinds that share a key: an action's scene and a resource's page hold a resource as a list
// does, a form's and an infolist's a record, and a dashboard's page its widgets' data as the widgets' scene does.
export function sceneKind(scene: Scene): SceneKind {
    if ('toasts' in scene) return 'notification';
    if ('menu' in scene) return 'menu';
    if ('actions' in scene) return 'action';
    if ('resourcePage' in scene) return 'resourcePage';
    if ('component' in scene) return 'page';
    if ('form' in scene) return 'form';
    if ('infolist' in scene) return 'infolist';
    if ('resource' in scene) return 'list';
    if ('widgets' in scene) return 'widgets';
    if ('dashboard' in scene) return 'dashboard';
    if ('renderHooks' in scene) return 'renderHook';
    return 'customPage';
}

export function isScene<K extends SceneKind>(scene: Scene, kind: K): scene is ScenesByKind[K] {
    return sceneKind(scene) === kind;
}
