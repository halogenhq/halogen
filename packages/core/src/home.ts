import type { CreatableResource, HiddenResource, Icon, NavigationItem, Panel } from './contract.gen';
import type { Translator } from './i18n';
import { navigationItems } from './navigation';
import { recentRecords, recentRecordUrl, type RecentRecord } from './recent-records';
import { storageOwnerKey, type StorageOwner } from './user-storage';

type HomePanel = Pick<Panel, 'path' | 'navigation' | 'creatableResources'>;

// `create` is where the user creates one of the resource's records, when they may.
export type HomeItem = { item: NavigationItem; create?: CreatableResource };
export type HomeGroup = { label?: string; items: HomeItem[] };

// The pages of the menu in its order, each child after its parent.
export function homeGroups({ navigation = [], creatableResources = [] }: HomePanel): HomeGroup[] {
    const created = new Map(creatableResources.map((resource) => [resource.url, resource]));
    return navigation
        .map((group) => ({
            label: group.label,
            items: navigationItems([group]).map((item) => ({
                item,
                create: created.get(`${item.url}/create`) ?? created.get(`${item.url}?create=1`),
            })),
        }))
        .filter((group) => group.items.length > 0);
}

export type HomeRecord = RecentRecord & { url: string; icon?: Icon };

// Those of the resources that the menu still lists, since the user may have lost a resource since.
export function homeRecords(owner: StorageOwner & { panel: HomePanel }): HomeRecord[] {
    const { path, navigation } = owner.panel;
    const items = new Map(navigationItems(navigation).map((item) => [item.url, item]));
    return recentRecords(storageOwnerKey(owner)).flatMap((record) => {
        const item = items.get(`${path}/${record.slug}`);
        return item ? [{ ...record, url: recentRecordUrl(path, record), icon: item.icon }] : [];
    });
}

// The sentence around the policy's method, which a renderer writes as code.
export function hiddenResourceText(t: Translator, { label }: HiddenResource): [before: string, after: string] {
    const [before = '', after = ''] = t('home.hidden', { label, policy: '\0' }).split('\0');
    return [before, after];
}
