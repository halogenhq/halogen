import type {
    ActionScene,
    CustomPageScene,
    DashboardScene,
    FormScene,
    InfolistScene,
    ListScene,
    MenuScene,
    NotificationScene,
    RenderHookScene,
    ResourcePageScene,
    Scene,
    WidgetsScene,
} from './case.gen';

/** Each kind of scene, with the scene it names. */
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
    notification: NotificationScene;
    menu: MenuScene;
};

/** What a scene shows, which its keys tell, since the frozen corpus gives a scene no `kind`. */
export type SceneKind = keyof ScenesByKind;

/**
 * The kind of `scene`, by the keys that it holds, in an order that tells apart the scenes that share one: an action's
 * scene and a resource's page hold a resource as a list does, a form's and an infolist's a record, and a dashboard's
 * page its widgets' data as the widgets' scene does.
 */
export function sceneKind(scene: Scene): SceneKind {
    if ('toasts' in scene) return 'notification';
    if ('menu' in scene) return 'menu';
    if ('actions' in scene) return 'action';
    if ('resourcePage' in scene) return 'resourcePage';
    if ('form' in scene) return 'form';
    if ('infolist' in scene) return 'infolist';
    if ('resource' in scene) return 'list';
    if ('widgets' in scene) return 'widgets';
    if ('dashboard' in scene) return 'dashboard';
    if ('renderHooks' in scene) return 'renderHook';
    return 'customPage';
}

/** Whether `scene` is of `kind`, which narrows it to that kind's scene. */
export function isScene<K extends SceneKind>(scene: Scene, kind: K): scene is ScenesByKind[K] {
    return sceneKind(scene) === kind;
}
